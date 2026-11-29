#include "SaveProfiles.hpp"

#include <chrono>
#include <fstream>
#include <stdexcept>
#include <system_error>

namespace fs = std::filesystem;

namespace {
    constexpr std::string_view ProfileRoot = "RustDash";

    constexpr rustdash::SaveFile SaveFiles[] = {
        {rustdash::SaveKind::Account, "CCGameManager"},
        {rustdash::SaveKind::Account, "CCGameManager.dat"},
        {rustdash::SaveKind::Account, "CCGameManager2"},
        {rustdash::SaveKind::Account, "CCGameManager2.dat"},
        {rustdash::SaveKind::Levels, "CCLocalLevels"},
        {rustdash::SaveKind::Levels, "CCLocalLevels.dat"},
        {rustdash::SaveKind::Levels, "CCLocalLevels2"},
        {rustdash::SaveKind::Levels, "CCLocalLevels2.dat"},
    };

    void requireDirectory(fs::path const& directory) {
        if (!fs::is_directory(fs::symlink_status(directory))) {
            throw fs::filesystem_error("Save folder is not a directory", directory,
                std::make_error_code(std::errc::not_a_directory));
        }
    }

    void checkProfileFiles(fs::path const& directory) {
        requireDirectory(directory);
        for (auto const& file : SaveFiles) {
            auto path = directory / file.name;
            auto status = fs::symlink_status(path);
            if (status.type() != fs::file_type::not_found && !fs::is_regular_file(status)) {
                throw fs::filesystem_error("Unexpected save file type", path,
                    std::make_error_code(std::errc::invalid_argument));
            }
        }
    }

    struct StagingDirectory {
        fs::path path;

        explicit StagingDirectory(fs::path const& profile) {
            auto stamp = std::chrono::steady_clock::now().time_since_epoch().count();
            auto name = profile.filename().string();
            for (int attempt = 0; attempt < 10; ++attempt) {
                path = profile.parent_path() / ("." + name + "-" + std::to_string(stamp) + "-" + std::to_string(attempt));
                if (fs::create_directory(path)) return;
            }
            throw std::runtime_error("Could not create a temporary save folder");
        }

        ~StagingDirectory() {
            std::error_code ignored;
            fs::remove_all(path, ignored);
        }
    };
}

std::optional<rustdash::SaveFile> rustdash::geometryDashSave(std::string_view path) {
    auto separator = path.find_last_of("/\\");
    auto name = separator == path.npos ? path : path.substr(separator + 1);
    for (auto const& file : SaveFiles) {
        if (file.name == name) return file;
    }
    return std::nullopt;
}

std::string rustdash::profileSavePrefix(std::string_view fingerprint) {
    if (fingerprint.size() != 24 || fingerprint.find_first_not_of("0123456789abcdef") != fingerprint.npos) {
        throw std::invalid_argument("Invalid profile fingerprint");
    }
    return std::string(ProfileRoot) + "/" + std::string(fingerprint) + "/";
}

void rustdash::prepareSaveProfile(fs::path const& saveRoot, std::string_view fingerprint) {
    if (!saveRoot.is_absolute()) throw std::invalid_argument("Invalid Geometry Dash save directory");
    auto profile = saveRoot / profileSavePrefix(fingerprint);
    // Trim the trailing separator so parent_path() is the common RustDash directory.
    profile = profile.parent_path();
    auto parent = profile.parent_path();
    fs::create_directory(parent);
    requireDirectory(parent);

    if (fs::symlink_status(profile).type() != fs::file_type::not_found) {
        checkProfileFiles(profile);
        return;
    }

    StagingDirectory staging(profile);
    auto legacyPrefix = "RustDash-" + std::string(fingerprint) + "-";
    for (auto const& file : SaveFiles) {
        auto source = saveRoot / (legacyPrefix + std::string(file.name));
        if (fs::is_regular_file(fs::symlink_status(source))) {
            fs::copy_file(source, staging.path / file.name);
        }
    }

    // Publish the complete folder at once. The marker also keeps a fresh profile
    // nonempty, so a concurrent migration cannot replace it with another folder.
    std::ofstream marker(staging.path / ".ready", std::ios::binary);
    marker.close();
    if (!marker) throw std::runtime_error("Could not prepare the private save folder");

    std::error_code error;
    fs::rename(staging.path, profile, error);
    if (error && fs::symlink_status(profile).type() == fs::file_type::not_found) {
        throw fs::filesystem_error("Could not publish the private save folder", profile, error);
    }
    checkProfileFiles(profile);
}
