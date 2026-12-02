#include "../mod/src/HubPagination.hpp"

#include <cassert>
#include <limits>

int main() {
    using rustdash::HubPagination;
    using enum HubPagination::Move;

    HubPagination pager;
    pager.search();
    assert(pager.next() == None);
    pager.complete(12, 2); // API page one, after filtering unconnectable entries.
    assert(pager.next() == Render && pager.offset() == 5);
    assert(pager.next() == Render && pager.offset() == 10);
    assert(pager.next() == Fetch && pager.page() == 2);
    assert(pager.previous() == None); // Wait for this response.
    pager.complete(7, 2);
    assert(pager.offset() == 0);
    assert(pager.previous() == Fetch && pager.page() == 1);
    pager.complete(12, 2);
    assert(pager.offset() == 10); // Return to the adjacent group, not the first.
    assert(pager.previous() == Render && pager.offset() == 5);

    pager.search();
    pager.failed();
    assert(pager.page() == 1 && pager.pages() == 1 && pager.offset() == 0);
    assert(pager.next() == None && pager.previous() == None);

    pager.search();
    pager.complete(5, std::numeric_limits<std::int64_t>::max());
    assert(pager.pages() == HubPagination::PageLimit);
    assert(pager.next() == Fetch && pager.page() == 2);
    pager.complete(0, 2);
    assert(pager.previous() == Fetch && pager.page() == 1);
    pager.complete(0, 2);
    assert(pager.offset() == 0);

    assert(pager.next() == Fetch);
    pager.complete(1, 2);
    assert(pager.previous() == Fetch);
    pager.complete(10, 2);
    assert(pager.offset() == 5); // No empty group for exact multiples of five.
}
