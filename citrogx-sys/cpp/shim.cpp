#include <citrogx/hand.hpp>
#include <3ds.h>
#include "shim.h"

namespace gx = citrogx;
namespace material = gx::hand;

namespace {
constexpr auto color   = material::keep(material::Raster);
constexpr auto look    = material::look({{color, color}});
constexpr auto pixels  = material::pixels(material::Opaque, material::NoDepth);
constexpr auto surface = material::surface(look, pixels);
constexpr float projection[4][4] = {{1,0,0,0},{0,1,0,0},{0,0,1,0},{0,0,0,1}};

static_assert(sizeof(gx::PlainVertex) == sizeof(CgxVertex));
}

extern "C" {
bool cgx_start(void)  { return gx::start(); }
void cgx_stop(void)   { gx::stop(); }
bool cgx_stopped(void){ return gx::stopped(); }
unsigned cgx_refreshes(void) { return gx::refreshes(); }   // vérifie le vrai type dans render.hpp
void cgx_wait_refresh(unsigned n) { gx::waitRefresh(n); }
void cgx_begin_step(unsigned p)   { gx::beginStep(p); }
void cgx_end_step(void)           { gx::endStep(); }

void cgx_setup_flat_screen(uint32_t rgba) {
    gx::viewport(0, 0, 400, 240);
    gx::scissor(0, 0, 400, 240);
    gx::flat(projection);
    gx::clearColor(rgba);
}
CgxVertex* cgx_vertices(unsigned n) {
    return reinterpret_cast<CgxVertex*>(gx::vertices<gx::PlainVertex>(n));
}
void cgx_draw_triangles(CgxVertex* v, unsigned n) {
    gx::batch(&surface, gx::eye(), gx::Primitive::Triangles,
              reinterpret_cast<gx::PlainVertex*>(v), n);
}
}
