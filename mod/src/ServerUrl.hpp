#pragma once

#include <optional>
#include <string>
#include <string_view>

namespace rustdash {
    inline constexpr std::string_view DefaultServerUrl = "https://rustdash-production.up.railway.app/";

    std::optional<std::string> normalizeServerUrl(std::string_view input);
    std::optional<std::string> normalizeServerInput(std::string_view input);
    bool sameServerAddress(std::string_view first, std::string_view second);
    std::optional<std::string_view> databaseEndpoint(std::string_view url);
}
