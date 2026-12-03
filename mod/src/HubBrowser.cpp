#include "HubBrowser.hpp"
#include "HubPagination.hpp"
#include "ServerManager.hpp"
#include "ServerUrl.hpp"

#include <Geode/Geode.hpp>
#include <Geode/ui/Popup.hpp>
#include <Geode/ui/TextInput.hpp>
#include <Geode/utils/async.hpp>
#include <Geode/utils/general.hpp>
#include <Geode/utils/web.hpp>

#include <cstddef>
#include <string>
#include <vector>

using namespace geode::prelude;

namespace {
    constexpr std::string_view DirectoryURL = "https://api.gdpshub.com/geode/get";
    constexpr char DirectoryWebsite[] = "https://www.gdpshub.com/find/";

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
        rustdash::HubPagination pagination;
        unsigned generation = 0;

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
            pagination.search();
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
            pagination.search();
            fetch();
        }

        void previous(CCObject*) { move(pagination.previous()); }

        void next(CCObject*) { move(pagination.next()); }

        void move(rustdash::HubPagination::Move action) {
            if (action == rustdash::HubPagination::Move::Render) render();
            else if (action == rustdash::HubPagination::Move::Fetch) fetch();
        }

        void website(CCObject*) { geode::utils::web::openLinkInBrowser(DirectoryWebsite); }

        void fetch() {
            listings.clear();
            results->removeAllChildren();
            status->setString("Loading servers");
            auto request = web::WebRequest();
            request.param("page", std::to_string(pagination.page()))
                .param("type", term.empty() ? "top" : "all")
                .param("search", term)
                .followRedirects(false)
                .timeout(asp::Duration::fromSecs(10));
            auto id = ++generation;
            geode::async::spawn(request.get(std::string(DirectoryURL)), [self = Ref(this), id](web::WebResponse response) {
                if (self->generation != id || !self->getParent()) return;
                if (!response.ok()) {
                    self->pagination.failed();
                    self->status->setString("Directory unavailable. Open the website.");
                    return;
                }
                auto json = response.json();
                if (!json) {
                    self->pagination.failed();
                    self->status->setString("Unexpected directory response");
                    return;
                }
                auto data = std::move(json).unwrap();
                if (!data["success"].asBool().unwrapOr(false) || !data["data"].isArray()) {
                    self->pagination.failed();
                    self->status->setString("No matching servers");
                    return;
                }
                for (auto const& item : data["data"]) {
                    if (self->listings.size() >= 100) break;
                    auto endpoint = rustdash::normalizeServerUrl(item["gdpsdb"].asString().unwrapOrDefault());
                    if (!endpoint) continue;
                    auto name = item["title"].asString().unwrapOr("Private server");
                    if (name.size() > 44) name = name.substr(0, 41) + "...";
                    self->listings.push_back({std::move(name), std::move(*endpoint)});
                }
                self->pagination.complete(self->listings.size(), data["totalPages"].asInt().unwrapOr(1));
                self->render();
            });
        }

        void render() {
            results->removeAllChildren();
            auto offset = pagination.offset();
            for (std::size_t i = offset; i < listings.size() && i < offset + rustdash::HubPagination::VisibleResults; ++i) {
                auto& listing = listings[i];
                auto* item = CCMenuItemSpriteExtra::create(
                    ButtonSprite::create(listing.title.c_str(), .44f), this, menu_selector(HubBrowser::select)
                );
                item->setTag(static_cast<int>(i));
                item->setPosition({180.f, 147.f - 23.f * static_cast<float>(i - offset)});
                results->addChild(item);
            }
            if (listings.empty()) status->setString("No connectable servers on this page");
            else status->setString(fmt::format("Directory page {} of {}", pagination.page(), pagination.pages()).c_str());
        }

        void select(CCObject* sender) {
            auto index = static_cast<std::size_t>(sender->getTag());
            if (index >= listings.size()) return;
            rustdash::confirmServerJoin(listings[index].title, listings[index].endpoint);
        }
    };
}

void showHubBrowser() {
    if (auto* browser = HubBrowser::create()) browser->show();
}
