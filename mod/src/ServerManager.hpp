#pragma once

#include <string>

namespace rustdash {
    std::string const& runningServer();
    bool privateSaveReady();
    void showServerManager();
    void confirmServerJoin(std::string name, std::string address);
}
