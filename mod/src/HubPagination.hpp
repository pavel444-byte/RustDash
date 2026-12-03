#pragma once

#include <algorithm>
#include <cstddef>
#include <cstdint>

namespace rustdash {
    class HubPagination {
    public:
        static constexpr std::size_t VisibleResults = 5;
        static constexpr int PageLimit = 100;

        enum class Move { None, Render, Fetch };

        int page() const { return m_page; }
        int pages() const { return m_pages; }
        std::size_t offset() const { return m_offset; }

        void search() {
            m_page = m_pages = 1;
            begin(false);
        }

        Move previous() {
            if (m_loading) return Move::None;
            if (m_offset > 0) {
                m_offset -= VisibleResults;
                return Move::Render;
            }
            if (m_page == 1) return Move::None;
            --m_page;
            begin(true);
            return Move::Fetch;
        }

        Move next() {
            if (m_loading) return Move::None;
            if (m_offset + VisibleResults < m_count) {
                m_offset += VisibleResults;
                return Move::Render;
            }
            if (m_page >= m_pages) return Move::None;
            ++m_page;
            begin(false);
            return Move::Fetch;
        }

        void complete(std::size_t count, std::int64_t totalPages) {
            m_count = count;
            m_pages = static_cast<int>(std::clamp<std::int64_t>(totalPages, 1, PageLimit));
            if (m_openLastGroup && count > 0) {
                m_offset = ((count - 1) / VisibleResults) * VisibleResults;
            }
            m_loading = false;
        }

        void failed() { m_loading = false; }

    private:
        void begin(bool openLastGroup) {
            m_offset = m_count = 0;
            m_openLastGroup = openLastGroup;
            m_loading = true;
        }

        int m_page = 1;
        int m_pages = 1;
        std::size_t m_offset = 0;
        std::size_t m_count = 0;
        bool m_openLastGroup = false;
        bool m_loading = false;
    };
}
