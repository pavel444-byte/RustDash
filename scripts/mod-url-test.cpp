#include "../mod/src/ServerUrl.hpp"

#include <cassert>

int main() {
    using rustdash::databaseEndpoint;
    using rustdash::normalizeServerInput;
    using rustdash::normalizeServerUrl;

    assert(normalizeServerUrl(" https://My-GDPS.test/database/ ") == "https://my-gdps.test/database/");
    assert(normalizeServerUrl("http://127.0.0.1:8080/database") == "http://127.0.0.1:8080/database/");
    assert(normalizeServerUrl("http://192.168.1.2:8080") == "http://192.168.1.2:8080/");
    assert(normalizeServerUrl("http://[::1]:8080") == "http://[::1]:8080/");
    assert(!normalizeServerUrl("http://example.com/database"));
    assert(!normalizeServerInput("games..local:8080"));
    assert(normalizeServerInput("games.local:8080") == "http://games.local:8080/");
    assert(!normalizeServerUrl("https://other.test@localhost/database"));
    assert(!normalizeServerUrl("https://my.test:99999/database"));
    assert(!normalizeServerUrl("https://my.test/database?token=1"));
    assert(!normalizeServerUrl("https://my.test/database/../"));
    assert(normalizeServerInput(rustdash::DefaultServerUrl) == rustdash::DefaultServerUrl);
    assert(normalizeServerInput(" 192.168.1.2:8080/database\r\n") == "http://192.168.1.2:8080/database/");
    assert(normalizeServerInput("localhost:8080") == "http://localhost:8080/");
    assert(!normalizeServerInput("127.0.0.256:8080"));
    assert(!normalizeServerInput("127.0.0.01"));
    assert(!normalizeServerUrl("https://256.0.0.1/"));
    assert(normalizeServerInput("127.0.0.255:65535") == "http://127.0.0.255:65535/");
    assert(normalizeServerInput("192.0.2.1") == "https://192.0.2.1/");
    assert(normalizeServerInput("1.2.3.test") == "https://1.2.3.test/");
    assert(normalizeServerInput("[::1]:8080") == "http://[::1]:8080/");
    assert(normalizeServerInput("My-GDPS.test/database") == "https://my-gdps.test/database/");
    assert(!normalizeServerInput("http://example.com/database"));
    assert(!normalizeServerInput("host.test\nother.test"));
    auto longUrl = std::string("https://test.local/") + std::string(221, 'a');
    assert(longUrl.size() == 240);
    assert(!normalizeServerUrl(longUrl));
    assert(rustdash::sameServerAddress(rustdash::DefaultServerUrl, "https://rustdash-production.up.railway.app/database/"));
    assert(!rustdash::sameServerAddress("https://other.test/", "https://other.test/database/"));
    assert(databaseEndpoint("https://www.boomlings.com/database/getGJLevels21.php") == "getGJLevels21.php");
    assert(databaseEndpoint("http://boomlings.com/database/accounts/loginGJAccount.php?x=1") == "accounts/loginGJAccount.php?x=1");
    assert(!databaseEndpoint("https://boomlings.com.example.test/database/getGJLevels21.php"));
    assert(!databaseEndpoint("https://www.boomlings.com/database/../../getGJLevels21.php"));
    assert(!databaseEndpoint("https://www.boomlings.com/music/track.mp3"));
}
