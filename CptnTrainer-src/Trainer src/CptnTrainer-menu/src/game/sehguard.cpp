// Part of CptnTrainer - distributed under the GNU Affero General Public
// License v3 with additional terms (LICENSE at the repository root).

// The `__try/__except` around the game's internal functions, for vehguard.rs.
// Only access violations are caught, after every vectored handler (the
// port's runtime included) has passed on them.

#if defined(_MSC_VER)
#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#endif

#include <cstdint>

namespace {

using Call = uint64_t (*)(uint64_t, uint64_t, uint64_t, uint64_t, uint64_t, uint64_t, uint64_t, uint64_t, uint64_t,
                          uint64_t);
using CallF3 = uint64_t (*)(uint64_t, uint64_t, float, uint64_t);

} // namespace

extern "C" uint64_t cptn_seh_call(uintptr_t f, uint64_t a, uint64_t b, uint64_t c, uint64_t d, const uint64_t* rest)
{
    const auto call = reinterpret_cast<Call>(f);
#if defined(_MSC_VER)
    __try {
        return call(a, b, c, d, rest[0], rest[1], rest[2], rest[3], rest[4], rest[5]);
    } __except (GetExceptionCode() == EXCEPTION_ACCESS_VIOLATION ? EXCEPTION_EXECUTE_HANDLER
                                                                  : EXCEPTION_CONTINUE_SEARCH) {
        return 0;
    }
#else
    // GNU builds have no SEH blocks: a plain call.
    return call(a, b, c, d, rest[0], rest[1], rest[2], rest[3], rest[4], rest[5]);
#endif
}

extern "C" uint64_t cptn_seh_call_f3(uintptr_t f, uint64_t a, uint64_t b, float c, uint64_t d)
{
    const auto call = reinterpret_cast<CallF3>(f);
#if defined(_MSC_VER)
    __try {
        return call(a, b, c, d);
    } __except (GetExceptionCode() == EXCEPTION_ACCESS_VIOLATION ? EXCEPTION_EXECUTE_HANDLER
                                                                  : EXCEPTION_CONTINUE_SEARCH) {
        return 0;
    }
#else
    return call(a, b, c, d);
#endif
}
