#include "../mod/src/SaveProfiles.hpp"

#include <cassert>
#include <fstream>
#include <future>
#include <iterator>

namespace fs = std::filesystem;
using namespace std::literals;

namespace {
    void writeFile(fs::path const& path, std::string_view value) {
        std::ofstream file(path, std::ios::binary);
        file << value;
        file.close();
        assert(file);
    }

    std::string readFile(fs::path const& path) {
        std::ifstream file(path, std::ios::binary);
        assert(file);
        return {std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>()};
    }
}

int main(int argc, char** argv) {
    assert(argc == 2);
    auto root = fs::absolute(argv[1]);
    assert(fs::is_directory(root));
    assert(fs::is_empty(root));

    constexpr auto first = "0123456789abcdef01234567"sv;
    constexpr auto second = "fedcba9876543210fedcba98"sv;
    constexpr auto blocked = "000000000000000000000000"sv;
    auto firstFolder = root / rustdash::profileSavePrefix(first);
    auto secondFolder = root / rustdash::profileSavePrefix(second);

    writeFile(root / "CCGameManager.dat", "official account");
    writeFile(root / "CCGameManager2.dat", "official backup");
    writeFile(root / "CCLocalLevels.dat", "official levels");

    auto oldAccount = root / ("RustDash-" + std::string(first) + "-CCGameManager.dat");
    auto oldBackup = root / ("RustDash-" + std::string(first) + "-CCGameManager2.dat");
    auto oldLevels = root / ("RustDash-" + std::string(first) + "-CCLocalLevels.dat");
    writeFile(oldAccount, "private account");
    writeFile(oldBackup, "private backup");
    writeFile(oldLevels, "private levels");

    auto migrate = [&] { rustdash::prepareSaveProfile(root, first); };
    auto worker = std::async(std::launch::async, migrate);
    migrate();
    worker.get();
    assert(readFile(firstFolder / "CCGameManager.dat") == "private account");
    assert(readFile(firstFolder / "CCGameManager2.dat") == "private backup");
    assert(readFile(firstFolder / "CCLocalLevels.dat") == "private levels");
    assert(readFile(oldAccount) == "private account");
    assert(readFile(oldBackup) == "private backup");
    assert(readFile(oldLevels) == "private levels");

    writeFile(firstFolder / "CCGameManager.dat", "new private progress");
    migrate();
    assert(readFile(firstFolder / "CCGameManager.dat") == "new private progress");

    rustdash::prepareSaveProfile(root, second);
    assert(firstFolder != secondFolder);
    assert(!fs::exists(secondFolder / "CCGameManager.dat"));
    assert(!fs::exists(secondFolder / "CCLocalLevels.dat"));
    writeFile(secondFolder / "CCGameManager.dat", "another server");
    assert(readFile(firstFolder / "CCGameManager.dat") == "new private progress");

    fs::create_directory_symlink(root, root / "RustDash" / blocked);
    try {
        rustdash::prepareSaveProfile(root, blocked);
        assert(false && "A profile directory cannot point to the official folder");
    } catch (fs::filesystem_error const&) {}

    fs::create_symlink(root / "CCLocalLevels.dat", secondFolder / "CCLocalLevels.dat");
    try {
        rustdash::prepareSaveProfile(root, second);
        assert(false && "A profile save file cannot point to an official save");
    } catch (fs::filesystem_error const&) {}

    assert(readFile(root / "CCGameManager.dat") == "official account");
    assert(readFile(root / "CCGameManager2.dat") == "official backup");
    assert(readFile(root / "CCLocalLevels.dat") == "official levels");

    auto accountBackup = rustdash::geometryDashSave("C:\\GeometryDash\\CCGameManager2.dat");
    auto localLevels = rustdash::geometryDashSave("RustDash/profile/CCLocalLevels.dat");
    assert(accountBackup && accountBackup->kind == rustdash::SaveKind::Account);
    assert(accountBackup->name == "CCGameManager2.dat");
    assert(localLevels && localLevels->kind == rustdash::SaveKind::Levels);
    assert(!rustdash::geometryDashSave("CCGameManagerCustom.dat"));
}
