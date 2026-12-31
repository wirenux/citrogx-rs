#pragma once
#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

  typedef struct { float x, y, z; uint8_t color[4]; } CgxVertex;

  bool      cgx_start(void);
  void      cgx_stop(void);
  bool      cgx_stopped(void);
  unsigned  cgx_refreshes(void);
  void      cgx_wait_refresh(unsigned n);
  void      cgx_begin_step(unsigned pictures);
  void      cgx_end_step(void);
  void      cgx_setup_flat_screen(uint32_t clear_rgba);
  CgxVertex* cgx_vertices(unsigned n);
  void      cgx_draw_triangles(CgxVertex* v, unsigned n);

#ifdef __cplusplus
}
#endif // __cplusplus
