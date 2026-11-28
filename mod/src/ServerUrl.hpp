#pragma once

#include <optional>
#include <string>
#include <string_view>

namespace rustdash {
    std::optional<std::string> normalizeServerUrl(std::string_view input);
    std::optional<std::string_view> databaseEndpoint(std::string_view url);
}
