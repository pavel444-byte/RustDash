#pragma once

#include <filesystem>
#include <optional>
#include <string>
#include <string_view>

namespace rustdash {
    enum class SaveKind { Account, Levels };

    struct SaveFile {
        SaveKind kind;
        std::string_view name;
    };

    std::optional<SaveFile> geometryDashSave(std::string_view path);
    std::string profileSavePrefix(std::string_view fingerprint);
    void prepareSaveProfile(std::filesystem::path const& saveRoot, std::string_view fingerprint);
}
