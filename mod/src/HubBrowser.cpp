#include "HubBrowser.hpp"
#include "ServerUrl.hpp"

#include <Geode/Geode.hpp>
#include <Geode/ui/Popup.hpp>
#include <Geode/ui/TextInput.hpp>
#include <Geode/utils/async.hpp>
#include <Geode/utils/general.hpp>
#include <Geode/utils/web.hpp>

#include <algorithm>
#include <cstddef>
#include <string>
#include <vector>

using namespace geode::prelude;

namespace {
    constexpr std::string_view DirectoryURL = "https://api.gdpshub.com/geode/get";
    constexpr char DirectoryWebsite[] = "https://www.gdpshub.com/find/";
    constexpr std::size_t VisibleResults = 5;
    constexpr int PageLimit = 100;

    struct Listing {
        std::string title;
        std::string endpoint;
    };

    class HubBrowser final : public Popup {
    public:
        static HubBrowser* create() {
            auto* popup = new HubBrowser;
            if (popup->setup()) {
                popup->autorelease();
                return popup;
            }
            delete popup;
            return nullptr;
        }

    private:
        TextInput* input = nullptr;
        CCLabelBMFont* status = nullptr;
        CCMenu* results = nullptr;
        std::string term;
        std::vector<Listing> listings;
        std::size_t offset = 0;
        unsigned generation = 0;
        int page = 1;
        int pages = 1;
        bool loading = false;

        bool setup() {
            if (!Popup::init(360.f, 252.f)) return false;
            setTitle("GDPS Hub");
            input = TextInput::create(200.f, "Find a private server");
            input->setMaxCharCount(64);
            input->setPosition({145.f, 195.f});
            m_mainLayer->addChild(input);

            addButton("Search", {287.f, 195.f}, menu_selector(HubBrowser::search));
            addButton("<", {64.f, 29.f}, menu_selector(HubBrowser::previous));
            addButton(">", {296.f, 29.f}, menu_selector(HubBrowser::next));
            addButton("Website", {180.f, 29.f}, menu_selector(HubBrowser::website));

            status = CCLabelBMFont::create("", "bigFont.fnt");
            status->setPosition({180.f, 171.f});
            status->setScale(.32f);
            m_mainLayer->addChild(status);

            results = CCMenu::create();
            results->setPosition({0.f, 0.f});
            m_mainLayer->addChild(results);
            fetch();
            return true;
        }

        void addButton(char const* label, CCPoint const& position, SEL_MenuHandler callback) {
            auto* item = CCMenuItemSpriteExtra::create(ButtonSprite::create(label, .52f), this, callback);
            item->setPosition(position);
            m_buttonMenu->addChild(item);
        }

        void search(CCObject*) {
            term = input->getString();
            page = 1;
            offset = 0;
            fetch();
        }

        void previous(CCObject*) {
            if (loading) return;
            if (offset >= VisibleResults) {
                offset -= VisibleResults;
                render();
            } else if (page > 1) {
                --page;
                fetch();
            }
        }

        void next(CCObject*) {
            if (loading) return;
            if (offset + VisibleResults < listings.size()) {
                offset += VisibleResults;
                render();
            } else if (page < pages) {
                ++page;
                fetch();
            }
        }

        void website(CCObject*) { geode::utils::web::openLinkInBrowser(DirectoryWebsite); }

        void fetch() {
            loading = true;
            offset = 0;
            listings.clear();
            results->removeAllChildren();
            status->setString("Loading servers");
            auto request = web::WebRequest();
            request.param("page", std::to_string(page))
                .param("type", term.empty() ? "top" : "all")
                .param("search", term)
                .followRedirects(false)
                .timeout(asp::Duration::fromSecs(10));
            auto id = ++generation;
            geode::async::spawn(request.get(std::string(DirectoryURL)), [self = Ref(this), id](web::WebResponse response) {
                if (self->generation != id || !self->getParent()) return;
                self->loading = false;
                if (!response.ok()) {
                    self->status->setString("Directory unavailable. Open the website.");
                    return;
                }
                auto json = response.json();
                if (!json) {
                    self->status->setString("Unexpected directory response");
                    return;
                }
                auto data = std::move(json).unwrap();
                if (!data["success"].asBool().unwrapOr(false) || !data["data"].isArray()) {
                    self->status->setString("No matching servers");
                    return;
                }
                self->pages = std::clamp(static_cast<int>(data["totalPages"].asInt().unwrapOr(1)), 1, PageLimit);
                for (auto const& item : data["data"]) {
                    if (self->listings.size() >= 100) break;
                    auto endpoint = rustdash::normalizeServerUrl(item["gdpsdb"].asString().unwrapOrDefault());
                    if (!endpoint) continue;
                    auto name = item["title"].asString().unwrapOr("Private server");
                    if (name.size() > 44) name = name.substr(0, 41) + "...";
                    self->listings.push_back({std::move(name), std::move(*endpoint)});
                }
                self->render();
            });
        }

        void render() {
            results->removeAllChildren();
            for (std::size_t i = offset; i < listings.size() && i < offset + VisibleResults; ++i) {
                auto& listing = listings[i];
                auto* item = CCMenuItemSpriteExtra::create(
                    ButtonSprite::create(listing.title.c_str(), .44f), this, menu_selector(HubBrowser::select)
                );
                item->setTag(static_cast<int>(i));
                item->setPosition({180.f, 147.f - 23.f * static_cast<float>(i - offset)});
                results->addChild(item);
            }
            if (listings.empty()) status->setString("No connectable servers on this page");
            else status->setString(fmt::format("Directory page {} of {}", page, pages).c_str());
        }

        void select(CCObject* sender) {
            auto index = static_cast<std::size_t>(sender->getTag());
            if (index >= listings.size()) return;
            auto endpoint = listings[index].endpoint;
            auto message = "Connect to this server after restarting?\n" + endpoint;
            geode::createQuickPopup("Connect to GDPS", std::move(message), "Cancel", "Save Server",
                [endpoint = std::move(endpoint)](FLAlertLayer*, bool confirmed) {
                    if (!confirmed) return;
                    auto* mod = Mod::get();
                    auto previous = mod->getSettingValue<std::string>("server-url");
                    mod->setSettingValue<std::string>("server-url", endpoint);
                    if (!mod->saveData()) {
                        mod->setSettingValue<std::string>("server-url", previous);
                        FLAlertLayer::create("Server Not Saved", "Geode could not save the server selection.", "OK")->show();
                        return;
                    }
                    FLAlertLayer::create("Server Saved", "Restart Geometry Dash to connect using a separate save profile.", "OK")->show();
                });
        }
    };
}

void showHubBrowser() {
    if (auto* browser = HubBrowser::create()) browser->show();
}
