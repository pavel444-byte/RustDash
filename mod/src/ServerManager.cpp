#include "ServerManager.hpp"
#include "ServerUrl.hpp"

#include <Geode/Geode.hpp>
#include <Geode/loader/SettingV3.hpp>
#include <Geode/ui/Button.hpp>
#include <Geode/ui/Popup.hpp>
#include <Geode/ui/TextInput.hpp>
#include <Geode/utils/general.hpp>
#include <Geode/utils/web.hpp>

#include <algorithm>
#include <optional>
#include <vector>

using namespace geode::prelude;

namespace {
    constexpr char SelectionKey[] = "server-url";
    constexpr char ServersKey[] = "saved-servers";
    constexpr std::size_t PageSize = 3;
    constexpr std::size_t MaxServers = 100;

    struct Server {
        std::string name;
        std::string address;
    };

    std::string addressName(std::string_view address) {
        address.remove_prefix(address.find("://") + 3);
        return std::string(address.substr(0, address.find('/')));
    }

    auto findServer(std::vector<Server>& servers, std::string_view address) {
        return std::ranges::find_if(servers, [address](auto const& server) {
            return rustdash::sameServerAddress(server.address, address);
        });
    }

    std::vector<Server> loadServers() {
        auto saved = Mod::get()->getSavedValue<matjson::Value>(ServersKey);
        std::vector<Server> servers;
        if (!saved.isArray()) {
            auto existing = rustdash::normalizeServerUrl(Mod::get()->getSettingValue<std::string>(SelectionKey));
            auto const existingIsRustDash = existing && rustdash::sameServerAddress(*existing, rustdash::DefaultServerUrl);
            servers.push_back({"RustDash", existingIsRustDash ? *existing : std::string(rustdash::DefaultServerUrl)});
            if (existing && !existingIsRustDash) {
                servers.push_back({addressName(*existing), *existing});
            }
            return servers;
        }

        for (auto const& entry : saved) {
            if (servers.size() == MaxServers) break;
            auto address = rustdash::normalizeServerUrl(entry["address"].asString().unwrapOrDefault());
            if (!address || findServer(servers, *address) != servers.end()) continue;
            auto name = entry["name"].asString().unwrapOrDefault();
            if (name.empty()) name = addressName(*address);
            servers.push_back({std::move(name), std::move(*address)});
        }
        return servers;
    }

    void message(char const* title, char const* text) {
        FLAlertLayer::create(title, text, "OK")->show();
    }

    bool persist(std::vector<Server> const& servers, std::optional<std::string> selection = std::nullopt) {
        auto* mod = Mod::get();
        auto json = matjson::Value::array();
        for (auto const& server : servers) {
            json.push(matjson::makeObject({{"name", server.name}, {"address", server.address}}));
        }
        auto previousServers = mod->setSavedValue(ServersKey, json);
        std::string previousSelection;
        if (selection) previousSelection = mod->setSettingValue<std::string>(SelectionKey, *selection);
        if (mod->saveData()) return true;

        mod->setSavedValue(ServersKey, previousServers);
        if (selection) mod->setSettingValue<std::string>(SelectionKey, previousSelection);
        message("Could Not Save", "Geode could not save your servers. Try again.");
        return false;
    }

    void confirmLogout() {
        auto pending = Mod::get()->getSettingValue<std::string>(SelectionKey);
        if (pending.empty() && rustdash::runningServer().empty()) {
            message("Official Server", "You are already using the official server.");
            return;
        }
        geode::createQuickPopup(
            "Log Out of GDPS", "Return to the official server? Your private saves will still be available when you join again.",
            "Cancel", "Log Out", [](FLAlertLayer*, bool confirmed) {
                if (confirmed && persist(loadServers(), std::string())) geode::utils::game::restart(true);
            }
        );
    }

    Button* addButton(CCNode* parent, char const* label, CCPoint position, Button::ButtonCallback callback) {
        auto* item = Button::createWithNode(ButtonSprite::create(label, .52f), std::move(callback));
        item->setPosition(position);
        parent->addChild(item);
        return item;
    }

    TextInput* addAddressInput(CCNode* parent, float width, CCPoint position, std::string_view value) {
        auto* input = TextInput::create(width, "Server address or IP");
        input->setMaxCharCount(240);
        input->setString(value);
        input->setPosition(position);
        parent->addChild(input);
        return input;
    }

    void pasteAddress(TextInput* input) {
        auto text = geode::utils::clipboard::read();
        if (text.empty()) {
            message("Clipboard Empty", "Copy a server address first.");
        } else if (auto address = rustdash::normalizeServerInput(text)) {
            input->setString(*address);
        } else {
            message("Invalid Address", "Copy a server URL, hostname, or local IP address.");
        }
    }

    class EditServer final : public Popup {
    public:
        static void showFor(Server const& server, Function<void()> changed) {
            auto* editor = new EditServer;
            if (!editor->setup(server, std::move(changed))) {
                delete editor;
                return;
            }
            editor->autorelease();
            editor->show();
        }

    private:
        TextInput* nameInput = nullptr;
        TextInput* addressInput = nullptr;
        std::string previousAddress;
        Function<void()> changed;

        bool setup(Server const& server, Function<void()> callback) {
            if (!Popup::init(358.f, 182.f)) return false;
            setTitle("Edit Server");
            previousAddress = server.address;
            changed = std::move(callback);

            nameInput = TextInput::create(308.f, "Server name");
            nameInput->setMaxCharCount(64);
            nameInput->setString(server.name);
            nameInput->setPosition({179.f, 116.f});
            m_mainLayer->addChild(nameInput);

            addressInput = addAddressInput(m_mainLayer, 245.f, {147.f, 75.f}, server.address);
            addButton(m_mainLayer, "Paste", {303.f, 75.f}, [this](Button*) { pasteAddress(addressInput); });
            addButton(m_mainLayer, "Remove", {97.f, 29.f}, [this](Button*) { removeServer(); });
            addButton(m_mainLayer, "Save", {261.f, 29.f}, [this](Button*) { saveServer(); });
            return true;
        }

        void saveServer() {
            auto address = rustdash::normalizeServerInput(addressInput->getString());
            if (!address) {
                message("Invalid Address", "Enter a server URL, hostname, or local IP address.");
                return;
            }
            auto servers = loadServers();
            auto server = findServer(servers, previousAddress);
            if (server == servers.end()) return;
            auto duplicate = findServer(servers, *address);
            if (duplicate != servers.end() && duplicate != server) {
                message("Already Saved", "That address is already in your server list.");
                return;
            }
            auto name = nameInput->getString();
            if (name.empty()) name = addressName(*address);
            if (!rustdash::sameServerAddress(server->address, *address)) server->address = std::move(*address);
            server->name = std::move(name);
            if (persist(servers)) finish();
        }

        void removeServer() {
            geode::createQuickPopup(
                "Remove Server", "Remove this entry from your list? You can add it again later.",
                "Cancel", "Remove", [self = Ref(this)](FLAlertLayer*, bool confirmed) {
                    if (!confirmed) return;
                    auto servers = loadServers();
                    std::erase_if(servers, [&](auto const& server) { return server.address == self->previousAddress; });
                    if (persist(servers)) self->finish();
                }
            );
        }

        void finish() {
            changed();
            onClose(nullptr);
        }
    };

    class ServerManager final : public Popup {
    public:
        static void open() {
            auto* manager = new ServerManager;
            if (!manager->setup()) {
                delete manager;
                return;
            }
            manager->autorelease();
            manager->show();
        }

    private:
        TextInput* input = nullptr;
        CCNode* rows = nullptr;
        CCLabelBMFont* status = nullptr;
        CCLabelBMFont* indicator = nullptr;
        Button* previousPage = nullptr;
        Button* nextPage = nullptr;
        std::size_t page = 0;

        bool setup() {
            if (!Popup::init(390.f, 262.f)) return false;
            setTitle("GDPS Servers");
            status = addLabel("Official server", {195.f, 212.f}, .39f, 340.f);
            input = addAddressInput(m_mainLayer, 244.f, {139.f, 182.f}, rustdash::DefaultServerUrl);

            addButton(m_mainLayer, "Paste", {294.f, 182.f}, [this](Button*) { pasteAddress(input); });
            addButton(m_mainLayer, "Add", {350.f, 182.f}, [this](Button*) { addServer(); });

            rows = CCNode::create();
            m_mainLayer->addChild(rows);
            indicator = addLabel("", {195.f, 54.f}, .36f, 95.f);
            previousPage = addButton(m_mainLayer, "<", {134.f, 54.f}, [this](Button*) { --page; render(); });
            nextPage = addButton(m_mainLayer, ">", {256.f, 54.f}, [this](Button*) { ++page; render(); });
            addButton(m_mainLayer, "Log Out", {136.f, 23.f}, [](Button*) { confirmLogout(); });

            if (!rustdash::runningServer().empty()) {
                addButton(m_mainLayer, "Register", {254.f, 23.f}, [](Button*) {
                    auto url = rustdash::runningServer() + "tools/account/registerAccount.php";
                    geode::utils::web::openLinkInBrowser(url);
                });
            }
            render();
            return true;
        }

        CCLabelBMFont* addLabel(char const* text, CCPoint position, float scale, float width) {
            auto* label = CCLabelBMFont::create(text, "bigFont.fnt");
            label->setPosition(position);
            label->limitLabelWidth(width, scale, .20f);
            m_mainLayer->addChild(label);
            return label;
        }

        void addServer() {
            auto address = rustdash::normalizeServerInput(input->getString());
            if (!address) {
                message("Invalid Address", "Enter a server URL, hostname, or local IP address.");
                return;
            }
            auto servers = loadServers();
            auto found = findServer(servers, *address);
            if (servers.size() == MaxServers && found == servers.end()) {
                message("Server List Full", "Remove a saved server before adding another.");
                return;
            }
            if (found == servers.end()) {
                servers.push_back({addressName(*address), *address});
                if (!persist(servers)) return;
                page = (servers.size() - 1) / PageSize;
                input->setString("");
            } else {
                page = static_cast<std::size_t>(found - servers.begin()) / PageSize;
            }
            render();
        }

        void render() {
            auto servers = loadServers();
            auto const& active = rustdash::runningServer();
            if (!active.empty() && !rustdash::privateSaveReady()) {
                status->setString("Private save profile unavailable");
                status->limitLabelWidth(340.f, .39f, .20f);
            } else if (!active.empty()) {
                auto server = findServer(servers, active);
                auto name = server == servers.end() ? addressName(active) : server->name;
                status->setString(fmt::format("Active: {}", name).c_str());
                status->limitLabelWidth(340.f, .39f, .20f);
            }
            auto last = servers.empty() ? 0 : (servers.size() - 1) / PageSize;
            page = std::min(page, last);
            rows->removeAllChildren();
            for (std::size_t i = page * PageSize; i < servers.size() && i < (page + 1) * PageSize; ++i) {
                auto const& server = servers[i];
                auto y = 146.f - 31.f * static_cast<float>(i % PageSize);
                auto* name = CCLabelBMFont::create(server.name.c_str(), "bigFont.fnt");
                name->setAnchorPoint({0.f, .5f});
                name->setPosition({18.f, y + 5.f});
                name->limitLabelWidth(232.f, .42f, .24f);
                rows->addChild(name);

                auto* address = CCLabelBMFont::create(server.address.c_str(), "chatFont.fnt");
                address->setAnchorPoint({0.f, .5f});
                address->setPosition({18.f, y - 7.f});
                address->limitLabelWidth(232.f, .60f, .20f);
                rows->addChild(address);

                if (server.address != active) {
                    addButton(rows, "Join", {294.f, y}, [server](Button*) {
                        rustdash::confirmServerJoin(server.name, server.address);
                    });
                }
                addButton(rows, "Edit", {351.f, y}, [this, server](Button*) {
                    EditServer::showFor(server, [self = Ref(this)] { self->render(); });
                });
            }
            indicator->setString(servers.empty() ? "No saved servers" : fmt::format("{} / {}", page + 1, last + 1).c_str());
            indicator->limitLabelWidth(110.f, .36f, .20f);
            previousPage->setVisible(page > 0);
            nextPage->setVisible(page < last);
        }
    };
}

std::string const& rustdash::runningServer() {
    static const auto address = normalizeServerUrl(Mod::get()->getSettingValue<std::string>(SelectionKey)).value_or("");
    return address;
}

void rustdash::confirmServerJoin(std::string name, std::string address) {
    auto parsed = normalizeServerUrl(address);
    if (!parsed) return;
    auto servers = loadServers();
    auto saved = findServer(servers, *parsed);
    if (saved != servers.end()) *parsed = saved->address;
    auto configured = normalizeServerUrl(Mod::get()->getSettingValue<std::string>(SelectionKey));
    if (*parsed == runningServer() && configured == parsed) {
        message("Server Active", "You are already using this server.");
        return;
    }

    auto prompt = fmt::format("Restart Geometry Dash to join?\n{}", *parsed);
    geode::createQuickPopup(
        "Join Server", std::move(prompt), "Cancel", "Join",
        [name = std::move(name), address = std::move(*parsed)](FLAlertLayer*, bool confirmed) {
            if (!confirmed) return;
            auto servers = loadServers();
            auto saved = findServer(servers, address);
            if (saved == servers.end()) {
                if (servers.size() == MaxServers) {
                    message("Server List Full", "Remove a saved server before adding another.");
                    return;
                }
                servers.push_back({name.empty() ? addressName(address) : name, address});
                saved = servers.end() - 1;
            }
            if (persist(servers, saved->address)) geode::utils::game::restart(true);
        }
    );
}

void rustdash::showServerManager() {
    ServerManager::open();
}

$on_mod(Loaded) {
    ButtonSettingPressedEventV3(Mod::get(), "server-actions").listen([](std::string_view action) {
        if (action == "manage") rustdash::showServerManager();
        else if (action == "logout") confirmLogout();
    }).leak();
}
