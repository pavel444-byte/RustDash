#include "ServerUrl.hpp"
#include "HubBrowser.hpp"
#include "ServerManager.hpp"
#include "SaveProfiles.hpp"

#include <Geode/Geode.hpp>
#include <Geode/loader/Dirs.hpp>
#include <Geode/modify/CCHttpClient.hpp>
#include <Geode/modify/GManager.hpp>
#include <Geode/modify/MenuLayer.hpp>
#include <Geode/utils/crypto.hpp>

#include <atomic>
#include <exception>

using namespace geode::prelude;

namespace {
    struct ServerProfile {
        std::string url;
        std::string savePath;
        bool storageReady = false;
    };

    ServerProfile const& profile() {
        static auto const selected = [] {
            auto const& address = rustdash::runningServer();
            if (address.empty()) return ServerProfile{};
            auto fingerprint = geode::sha256(address).toString().substr(0, 24);
            ServerProfile profile{address, rustdash::profileSavePrefix(fingerprint)};
            try {
                rustdash::prepareSaveProfile(geode::dirs::getSaveDir().native(), fingerprint);
                profile.storageReady = true;
            } catch (std::exception const& error) {
                log::error("Could not prepare the RustDash save folder: {}", error.what());
            }
            return profile;
        }();
        return selected;
    }

    std::atomic_flag accountSaveIsolated;
    std::atomic_flag levelSaveIsolated;

    std::atomic_flag& saveIsolated(rustdash::SaveKind kind) {
        return kind == rustdash::SaveKind::Account ? accountSaveIsolated : levelSaveIsolated;
    }
}

bool rustdash::privateSaveReady() {
    return accountSaveIsolated.test() && levelSaveIsolated.test();
}

class $modify(RustDashSaves, GManager) {
    void setup() {
        auto const& selected = profile();
        auto file = rustdash::geometryDashSave(m_fileName);
        if (selected.url.empty() || m_setup || !file) {
            return GManager::setup();
        }
        m_fileName = selected.savePath + std::string(file->name);
        GManager::setup();
        if (selected.storageReady) saveIsolated(file->kind).test_and_set();
    }

    void loadDataFromFile(std::string const& filename) {
        auto const& selected = profile();
        auto file = rustdash::geometryDashSave(filename);
        if (selected.url.empty() || !file) {
            return GManager::loadDataFromFile(filename);
        }
        if (!selected.storageReady) {
            firstLoad();
            return;
        }

        auto path = selected.savePath + std::string(file->name);
        auto managerFile = rustdash::geometryDashSave(m_fileName);
        if (managerFile && managerFile->kind == file->kind) {
            m_fileName = selected.savePath + std::string(managerFile->name);
        }
        GManager::loadDataFromFile(path);
        if (managerFile && managerFile->kind == file->kind) saveIsolated(file->kind).test_and_set();
    }

    bool save(bool async) {
        auto const& selected = profile();
        auto file = rustdash::geometryDashSave(m_fileName);
        if (!selected.url.empty() && file) {
            // Saving before a private profile has loaded could copy official account data.
            if (!selected.storageReady || !saveIsolated(file->kind).test()) return false;
            if (!m_fileName.starts_with(selected.savePath)) {
                m_fileName = selected.savePath + std::string(file->name);
            }
        }
        return GManager::save(async);
    }
};

class $modify(RustDashRequests, CCHttpClient) {
    void send(CCHttpRequest* request) {
        auto const& selected = profile();
        if (!selected.url.empty()) {
            if (auto endpoint = rustdash::databaseEndpoint(request->getUrl())) {
                if (rustdash::privateSaveReady()) {
                    auto target = selected.url;
                    target += *endpoint;
                    request->setUrl(target.c_str());
                } else {
                    // Requests made before the private account was loaded must not carry official credentials.
                    request->setUrl("http://127.0.0.1:1/");
                }
            }
        }
        CCHttpClient::send(request);
    }
};

class $modify(RustDashMenu, MenuLayer) {
    bool init() {
        if (!profile().url.empty()) {
            GameManager::get();
            LocalLevelManager::get();
        }
        if (!MenuLayer::init()) return false;

        auto button = CCMenuItemSpriteExtra::create(
            ButtonSprite::create("GDPS", 0.65f), this, menu_selector(RustDashMenu::onPrivateServer)
        );
        button->setID("private-server-button"_spr);
        auto menu = CCMenu::create();
        menu->setID("private-server-menu"_spr);
        auto size = CCDirector::sharedDirector()->getWinSize();
        menu->setPosition({size.width - 40.f, size.height - 60.f});
        menu->addChild(button);
        auto hub = CCMenuItemSpriteExtra::create(
            ButtonSprite::create("Hub", 0.55f), this, menu_selector(RustDashMenu::onHub)
        );
        hub->setID("directory-button"_spr);
        hub->setPosition({0.f, -28.f});
        menu->addChild(hub);
        addChild(menu);
        return true;
    }

    void onHub(CCObject*) { showHubBrowser(); }

    void onPrivateServer(CCObject*) { rustdash::showServerManager(); }
};
