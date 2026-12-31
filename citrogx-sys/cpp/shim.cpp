#include <citrogx/hand.hpp>
#include <cstdint>
#include <cstring>

namespace {
namespace gx = citrogx;
namespace material = gx::hand;

constexpr auto kColor = material::times(material::Image0, material::Raster);
constexpr auto kLook = material::look({{kColor, material::keep(material::Raster)}});
constexpr auto kPixels =
    material::pixels(material::Opaque, material::DepthWritten, gx::native::Cull::Back);

gx::native::Image* makeChecker(std::uint32_t width, std::uint32_t height, const std::uint8_t* data) {
    if (width == 0 || height == 0) {
        return nullptr;
    }
    const std::uint32_t alloc_w = (width < 8) ? 8 : width;
    const std::uint32_t alloc_h = (height < 8) ? 8 : height;

    auto* image = gx::keepImage(gx::native::PixelFormat::L8, alloc_w, alloc_h);
    if (!image) {
        return nullptr;
    }
    image->minFilter = image->magFilter = 0;

    auto* texels = static_cast<std::uint8_t*>(gx::pixelsOf(image));
    if (!texels) {
        return nullptr;
    }

    std::memset(texels, 0, static_cast<std::size_t>(image->width) * image->height);

    for (unsigned y = 0; y < image->height; ++y) {
        for (unsigned x = 0; x < image->width; ++x) {
            const unsigned sx = (x * width) / image->width;
            const unsigned sy = (y * height) / image->height;
            const std::uint8_t v = data
                ? data[sy * width + sx]
                : (((sx + sy) & 1u) ? 255u : 96u);
            texels[gx::native::texelIndex(x, y, image->width)] = v;
        }
    }
    return image;
}

void writeCube(gx::Vertex* v) {
    struct Point {
        float x, y, z;
    };
    constexpr float uv_max = 3.0f / 8.0f;
    auto face = [&v](Point ll, Point tl, Point tr, Point lr,
                     std::uint8_t r, std::uint8_t g, std::uint8_t b) {
        v[0] = {ll.x, ll.y, ll.z, 0.0f,   0.0f,   {r, g, b, 255}};
        v[1] = {tl.x, tl.y, tl.z, 0.0f,   uv_max, {r, g, b, 255}};
        v[2] = {tr.x, tr.y, tr.z, uv_max, uv_max, {r, g, b, 255}};
        v[3] = {lr.x, lr.y, lr.z, uv_max, 0.0f,   {r, g, b, 255}};
        v += 4;
    };
    face({-1, -1, 1}, {-1, 1, 1}, {1, 1, 1}, {1, -1, 1}, 72, 200, 255);
    face({1, -1, -1}, {1, 1, -1}, {-1, 1, -1}, {-1, -1, -1}, 72, 200, 255);
    face({1, -1, 1}, {1, 1, 1}, {1, 1, -1}, {1, -1, -1}, 255, 120, 88);
    face({-1, -1, -1}, {-1, 1, -1}, {-1, 1, 1}, {-1, -1, 1}, 255, 120, 88);
    face({-1, 1, 1}, {-1, 1, -1}, {1, 1, -1}, {1, 1, 1}, 255, 224, 112);
    face({-1, -1, -1}, {-1, -1, 1}, {1, -1, 1}, {1, -1, -1}, 255, 224, 112);
}
} // namespace

extern "C" {

bool cgx_start() {
    return gx::start();
}

void cgx_stop() {
    gx::stop();
}

bool cgx_stopped() {
    return gx::stopped();
}

uint32_t cgx_refreshes() {
    return gx::refreshes();
}

void cgx_wait_refresh(uint32_t n) {
    gx::waitRefresh(n);
}

void cgx_begin_step(uint32_t pictures) {
    gx::beginStep(pictures);
}

void cgx_end_step() {
    gx::endStep();
}

void cgx_setup_flat_screen(uint32_t clear_rgba) {
    gx::viewport(0, 0, 400, 240);
    gx::scissor(0, 0, 400, 240);
    gx::clearColor(clear_rgba);
}

gx::Vertex* cgx_vertices(uint32_t n) {
    return gx::vertices<gx::Vertex>(n);
}

void cgx_draw_triangles(gx::Vertex* v, uint32_t n) {
    if (!v || n == 0) {
        return;
    }
    static gx::Matrix identity{{{1, 0, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, 0}}};
    gx::Pose pose{};
    pose.now = &identity;
    pose.before = &identity;
    pose.count = 1;

    constexpr auto flatHalf = material::keep(material::Raster);
    constexpr auto flatLook = material::look({material::Stage{flatHalf, flatHalf}});
    constexpr auto flatPixels =
        material::pixels(material::Opaque, material::NoDepth, gx::native::Cull::None);

    auto* surface = gx::keep<gx::Surface>();
    if (!surface) {
        return;
    }
    *surface = material::surface(flatLook, flatPixels);
    gx::batch(surface, &pose, gx::Primitive::Triangles, v, n);
}

bool cgx_shim_draw_cube(
    const float (*view)[4],
    const float (*projection)[4],
    std::uint32_t clear_color,
    const float (*before_m)[4],
    const float (*now_m)[4],
    std::uint32_t tex_w,
    std::uint32_t tex_h,
    const std::uint8_t* tex_data
) {
    gx::viewport(0, 0, 400, 240);
    gx::scissor(0, 0, 400, 240);

    gx::Matrix view_mat{};
    for (int r = 0; r < 3; ++r) {
        for (int c = 0; c < 4; ++c) {
            view_mat.m[r][c] = view[r][c];
        }
    }

    float proj[4][4]{};
    for (int r = 0; r < 4; ++r) {
        for (int c = 0; c < 4; ++c) {
            proj[r][c] = projection[r][c];
        }
    }

    gx::camera(gx::Slot::Scene, view_mat, proj);
    gx::clearColor(clear_color);

    struct Cube {
        gx::Matrix before;
        gx::Matrix now;
        gx::Pose pose;
        gx::Surface surface;
    };
    auto* cube = gx::keep<Cube>();
    auto* image = makeChecker(tex_w, tex_h, tex_data);
    auto* vertices = gx::vertices<gx::Vertex>(24);
    if (!cube || !image || !vertices) {
        return false;
    }

    for (int r = 0; r < 3; ++r) {
        for (int c = 0; c < 4; ++c) {
            cube->before.m[r][c] = before_m[r][c];
            cube->now.m[r][c] = now_m[r][c];
        }
    }

    cube->pose = {};
    cube->pose.now = &cube->now;
    cube->pose.before = &cube->before;
    cube->pose.count = 1;
    cube->surface = material::surface(kLook, kPixels);
    cube->surface.image[0] = image;

    writeCube(vertices);
    gx::batch(&cube->surface, &cube->pose, gx::Primitive::Quads, vertices, 24);
    return true;
}

} // extern "C"
