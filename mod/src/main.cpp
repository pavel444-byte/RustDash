#include "ServerUrl.hpp"
#include "HubBrowser.hpp"
#include "ServerManager.hpp"

#include <Geode/Geode.hpp>
#include <Geode/modify/CCHttpClient.hpp>
#include <Geode/modify/GManager.hpp>
#include <Geode/modify/MenuLayer.hpp>
#include <Geode/utils/crypto.hpp>

#include <atomic>

using namespace geode::prelude;

namespace {
    struct ServerProfile {
        std::string url;
        std::string savePrefix;
    };

    ServerProfile const& profile() {
        static auto const selected = [] {
            auto const& address = rustdash::runningServer();
            if (address.empty()) return ServerProfile{};
            auto fingerprint = geode::sha256(address).toString().substr(0, 24);
            return ServerProfile{address, "RustDash-" + fingerprint + "-"};
        }();
        return selected;
    }

    std::atomic_flag accountSaveIsolated;
    std::atomic_flag levelSaveIsolated;
}

bool rustdash::privateSaveReady() {
    return accountSaveIsolated.test() && levelSaveIsolated.test();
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
