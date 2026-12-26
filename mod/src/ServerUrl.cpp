#include "ServerUrl.hpp"

#include <algorithm>
#include <array>
#include <charconv>

namespace {
    bool isHostCharacter(char c) {
        return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
               (c >= '0' && c <= '9') || c == '-' || c == '.';
    }

    bool isPathCharacter(char c) {
        return isHostCharacter(c) || c == '/' || c == '_';
    }

    std::string_view trim(std::string_view text) {
        auto first = text.find_first_not_of(" \t\r\n");
        if (first == text.npos) return {};
        return text.substr(first, text.find_last_not_of(" \t\r\n") - first + 1);
    }

    enum class HostKind { Local, Remote, Invalid };

    HostKind classifyHost(std::string_view host) {
        if (host == "localhost" || host == "[::1]" || host.ends_with(".local")) {
            return HostKind::Local;
        }
        // A malformed dotted quad must not fall through to HTTPS as a hostname.
        if (host.find_first_not_of("0123456789.") != host.npos || std::ranges::count(host, '.') != 3) {
            return HostKind::Remote;
        }

        std::array<unsigned, 4> octets{};
        for (auto& octet : octets) {
            auto dot = host.find('.');
            auto part = host.substr(0, dot);
            if (part.empty() || (part.size() > 1 && part[0] == '0')) {
                return HostKind::Invalid;
            }
            auto result = std::from_chars(part.data(), part.data() + part.size(), octet);
            if (result.ec != std::errc{} || result.ptr != part.data() + part.size() || octet > 255) {
                return HostKind::Invalid;
            }
            host = dot == host.npos ? std::string_view{} : host.substr(dot + 1);
        }
        bool local = octets[0] == 127 || octets[0] == 10 ||
                     (octets[0] == 172 && octets[1] >= 16 && octets[1] <= 31) ||
                     (octets[0] == 192 && octets[1] == 168);
        return local ? HostKind::Local : HostKind::Remote;
    }
}

std::optional<std::string> rustdash::normalizeServerUrl(std::string_view input) {
    input = trim(input);
    if (input.empty() || input.size() > 240) {
        return std::nullopt;
    }
    auto secure = input.starts_with("https://");
    if (!secure && !input.starts_with("http://")) {
        return std::nullopt;
    }

    auto schemeLength = secure ? 8u : 7u;
    auto slash = input.find('/', schemeLength);
    auto authority = input.substr(schemeLength, slash == input.npos ? input.npos : slash - schemeLength);
    auto path = slash == input.npos ? std::string_view{} : input.substr(slash);
    auto hostLength = authority.find(':');
    if (authority.starts_with('[')) {
        auto close = authority.find(']');
        if (close == authority.npos || close < 2 ||
            authority.substr(1, close - 1).find_first_not_of("0123456789abcdefABCDEF:") != authority.npos) {
            return std::nullopt;
        }
        hostLength = close + 1;
    } else {
        auto name = authority.substr(0, hostLength);
        if (name.empty() || name.front() == '.' || name.back() == '.' || name.contains("..") ||
            !std::ranges::all_of(name, isHostCharacter)) {
            return std::nullopt;
        }
    }
    if (hostLength != authority.npos && hostLength < authority.size()) {
        auto portText = authority.substr(hostLength + 1);
        unsigned port = 0;
        auto result = std::from_chars(portText.data(), portText.data() + portText.size(), port);
        if (authority[hostLength] != ':' || result.ec != std::errc{} ||
            result.ptr != portText.data() + portText.size() || port == 0 || port > 65535) {
            return std::nullopt;
        }
    }
    if (!std::ranges::all_of(path, isPathCharacter) || path.contains("//") ||
        path.contains("/../") || path.contains("/./") || path.ends_with("/..") || path.ends_with("/.")) {
        return std::nullopt;
    }

    std::string host(authority.substr(0, hostLength));
    for (auto& c : host) {
        if (c >= 'A' && c <= 'Z') c += 'a' - 'A';
    }
    auto kind = classifyHost(host);
    if (kind == HostKind::Invalid || (!secure && kind != HostKind::Local)) {
        return std::nullopt;
    }

    std::string normalized(input.substr(0, schemeLength));
    normalized += host;
    normalized += authority.substr(host.size());
    normalized += path;
    if (!normalized.ends_with('/')) normalized += '/';
    if (normalized.size() > 240) return std::nullopt;
    return normalized;
}

std::optional<std::string> rustdash::normalizeServerInput(std::string_view input) {
    input = trim(input);
    if (input.empty() || input.size() > 240) return std::nullopt;
    if (input.contains("://")) return normalizeServerUrl(input);

    // Without a scheme, use HTTP only for local addresses.
    if (auto local = normalizeServerUrl("http://" + std::string(input))) return local;
    return normalizeServerUrl("https://" + std::string(input));
}

bool rustdash::sameServerAddress(std::string_view first, std::string_view second) {
    // RustDash exposes both routes. Keep the selected spelling for existing save files.
    auto isRustDash = [](std::string_view address) {
        return address.starts_with(DefaultServerUrl) &&
            (address == DefaultServerUrl || address.substr(DefaultServerUrl.size()) == "database/");
    };
    return first == second || (isRustDash(first) && isRustDash(second));
}

std::optional<std::string_view> rustdash::databaseEndpoint(std::string_view url) {
    if (url.starts_with("https://")) url.remove_prefix(8);
    else if (url.starts_with("http://")) url.remove_prefix(7);
    else return std::nullopt;

    constexpr std::string_view official = "www.boomlings.com/database/";
    constexpr std::string_view alternate = "boomlings.com/database/";
    if (url.starts_with(official)) url.remove_prefix(official.size());
    else if (url.starts_with(alternate)) url.remove_prefix(alternate.size());
    else return std::nullopt;

    auto endpoint = url.substr(0, url.find('?'));
    if (!endpoint.ends_with(".php") || endpoint.contains("..") || endpoint.contains("//") ||
        !std::ranges::all_of(endpoint, isPathCharacter)) {
        return std::nullopt;
    }
    return url;
}
