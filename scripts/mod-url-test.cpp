#include "../mod/src/ServerUrl.hpp"

#include <cassert>

int main() {
    using rustdash::databaseEndpoint;
    using rustdash::normalizeServerUrl;

    assert(normalizeServerUrl(" https://My-GDPS.test/database/ ") == "https://my-gdps.test/database/");
    assert(normalizeServerUrl("http://127.0.0.1:8080/database") == "http://127.0.0.1:8080/database/");
    assert(normalizeServerUrl("http://192.168.1.2:8080") == "http://192.168.1.2:8080/");
    assert(normalizeServerUrl("http://[::1]:8080") == "http://[::1]:8080/");
    assert(!normalizeServerUrl("http://example.com/database"));
    assert(!normalizeServerUrl("https://other.test@localhost/database"));
    assert(!normalizeServerUrl("https://my.test:99999/database"));
    assert(!normalizeServerUrl("https://my.test/database?token=1"));
    assert(!normalizeServerUrl("https://my.test/database/../"));
    assert(databaseEndpoint("https://www.boomlings.com/database/getGJLevels21.php") == "getGJLevels21.php");
    assert(databaseEndpoint("http://boomlings.com/database/accounts/loginGJAccount.php?x=1") == "accounts/loginGJAccount.php?x=1");
    assert(!databaseEndpoint("https://boomlings.com.example.test/database/getGJLevels21.php"));
    assert(!databaseEndpoint("https://www.boomlings.com/database/../../getGJLevels21.php"));
    assert(!databaseEndpoint("https://www.boomlings.com/music/track.mp3"));
}
