#include "ServerUrl.hpp"
#include "HubBrowser.hpp"

#include <Geode/Geode.hpp>
#include <Geode/modify/CCHttpClient.hpp>
#include <Geode/modify/GManager.hpp>
#include <Geode/modify/MenuLayer.hpp>
#include <Geode/ui/GeodeUI.hpp>
#include <Geode/ui/Popup.hpp>
#include <Geode/utils/crypto.hpp>
#include <Geode/utils/web.hpp>

#include <atomic>

using namespace geode::prelude;

namespace {
    struct ServerProfile {
        std::string url;
        std::string savePrefix;
        bool invalid = false;
    };

    ServerProfile const& profile() {
        static auto const selected = [] {
            auto configured = Mod::get()->getSettingValue<std::string>("server-url");
            if (configured.empty()) return ServerProfile{};

            auto base = rustdash::normalizeServerUrl(configured);
            if (!base) return ServerProfile{.invalid = true};

            auto fingerprint = geode::sha256(*base).toString().substr(0, 24);
            return ServerProfile{*base, "RustDash-" + fingerprint + "-"};
        }();
        return selected;
    }

    std::atomic_flag accountSaveIsolated;
    std::atomic_flag levelSaveIsolated;

    bool saveProfileReady() {
        return accountSaveIsolated.test() && levelSaveIsolated.test();
    }
}

class $modify(RustDashSaves, GManager) {
    void setup() {
        auto const& selected = profile();
        if (!selected.url.empty() && !m_setup) {
            if (m_fileName == "CCGameManager" || m_fileName == "CCGameManager.dat") {
                m_fileName.insert(0, selected.savePrefix);
                accountSaveIsolated.test_and_set();
            } else if (m_fileName == "CCLocalLevels" || m_fileName == "CCLocalLevels.dat") {
                m_fileName.insert(0, selected.savePrefix);
                levelSaveIsolated.test_and_set();
            }
        }
        GManager::setup();
    }
};

class $modify(RustDashRequests, CCHttpClient) {
    void send(CCHttpRequest* request) {
        auto const& selected = profile();
        if (!selected.url.empty()) {
            if (auto endpoint = rustdash::databaseEndpoint(request->getUrl())) {
                if (saveProfileReady()) {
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

    void onPrivateServer(CCObject*) {
        auto const& selected = profile();
        auto settings = [](FLAlertLayer*, bool edit) {
            if (edit) geode::openSettingsPopup(Mod::get());
        };
        if (selected.invalid) {
            geode::createQuickPopup("Private Server", "Enter a valid HTTPS or local HTTP server URL and restart the game.",
                "Close", "Settings", settings);
        } else if (selected.url.empty()) {
            geode::createQuickPopup("Private Server", "Official server active. Set a server URL and restart to switch.",
                "Close", "Settings", settings);
        } else if (!saveProfileReady()) {
            geode::createQuickPopup("Private Server", "The private save profile could not start.",
                "Close", "Settings", settings);
        } else {
            geode::createQuickPopup("Private Server", "Active profile:\n" + selected.url,
                "Register", "Settings", [](FLAlertLayer*, bool edit) {
                    if (edit) {
                        geode::openSettingsPopup(Mod::get());
                    } else {
                        auto url = profile().url + "tools/account/registerAccount.php";
                        geode::utils::web::openLinkInBrowser(url);
                    }
                });
        }
    }
};
