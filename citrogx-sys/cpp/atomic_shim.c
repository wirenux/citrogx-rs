#include <stdint.h>
#include <3ds/synchronization.h>

uint32_t __atomic_exchange_4(volatile void *ptr, uint32_t val, int memorder) {
    (void)memorder;
    return (uint32_t)AtomicSwap((s32 *)ptr, (s32)val);
}

uint32_t __atomic_fetch_add_4(volatile void *ptr, uint32_t val, int memorder) {
    (void)memorder;
    volatile s32 *p = (volatile s32 *)ptr;
    s32 old;
    do {
        old = *p;
    } while (__sync_val_compare_and_swap(p, old, old + (s32)val) != old);
    return (uint32_t)old;
}
