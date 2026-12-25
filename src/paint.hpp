// Compose vector art and embedded material sheets once per variation. SDL batches the cached textures.
using U = unsigned;
constexpr U ink = 0x10191f, steel = 0x708695, ice = 0xdbe8e7, amber = 0xf6b457, red = 0xc04d35,
            moss = 0x586850, slate = 0x354951;
static U blend(U a, U b, double k) {
  auto m = [&](int shift) { return int(((a >> shift) & 255) * (1 - k) + ((b >> shift) & 255) * k); };
  return (m(16) << 16) | (m(8) << 8) | m(0);
}
static unsigned rng = 17;
static int r(int n) {
  rng = 1664525 * rng + 1013904223;
  return (rng >> 8) % n;
}
static void color(U v, double a = 1) {
  cairo_set_source_rgba(ctx, (v >> 16) / 255., ((v >> 8) & 255) / 255., (v & 255) / 255., a);
}
static void rect(double x, double y, double w, double h, U col, double a = 1) {
  color(col, a);
  cairo_rectangle(ctx, x, y, w, h);
  cairo_fill(ctx);
}
static void ell(double x, double y, double w, double h, U col, double a = 1) {
  cairo_save(ctx);
  cairo_translate(ctx, x, y);
  cairo_scale(ctx, w, h);
  cairo_arc(ctx, 0, 0, 1, 0, 6.284);
  color(col, a);
  cairo_fill(ctx);
  cairo_restore(ctx);
}
static void path(initializer_list<double> p, U col, double width = 0, double a = 1) {
  auto it = p.begin();
  cairo_move_to(ctx, *it, *(it + 1));
  it += 2;
  while (it != p.end()) {
    cairo_line_to(ctx, *it, *(it + 1));
    it += 2;
  }
  color(col, a);
  if (width) {
    cairo_set_line_width(ctx, width);
    cairo_stroke(ctx);
  } else {
    cairo_close_path(ctx);
    cairo_fill(ctx);
  }
}
static void ln(double x, double y, double u, double v, U col, double width = 1, double a = 1) {
  path({x, y, u, v}, col, width, a);
}
static void fontface(double size, int f);
static void mark(double x, double y, int size, const char *msg, U col, int f = 1) {
  fontface(size, f);
  color(col);
  cairo_move_to(ctx, x, y);
  cairo_show_text(ctx, msg);
}
static void stop(cairo_pattern_t *g, double p, U v, double a = 1) {
  cairo_pattern_add_color_stop_rgba(g, p, (v >> 16) / 255., ((v >> 8) & 255) / 255., (v & 255) / 255., a);
}
static void glow(double x, double y, double rad, U col, double a) {
  auto *g = cairo_pattern_create_radial(x, y, 0, x, y, rad);
  stop(g, 0, col, a);
  stop(g, 1, col, 0);
  cairo_set_source(ctx, g);
  // A radial gradient is transparent beyond its radius. Restrict the
  // rasterizer to this area even inside an isometric transform.
  cairo_rectangle(ctx, x - rad - 1, y - rad - 1, 2 * rad + 2, 2 * rad + 2);
  cairo_fill(ctx);
  cairo_pattern_destroy(g);
}
static void gradient(double x, double y, double u, double v, U a, U b, double aa = 1, double ba = 1) {
  auto *g = cairo_pattern_create_linear(x, y, u, v);
  stop(g, 0, a, aa);
  stop(g, 1, b, ba);
  cairo_set_source(ctx, g);
  cairo_paint(ctx);
  cairo_pattern_destroy(g);
}
#include "stencil.hpp"
#include "assets.hpp"
#include "controls.hpp"
#include "ironworks.hpp"
#include "armory.hpp"
#include "district.hpp"
#include "actor.hpp"
#include "landmarks.hpp"
static Texture make_art(int k, int v, int n, int skin) {
  rng = 17 + v * 64 + n;
  if (k == 0)
    return poster();
  if (k == 1)
    return districtCard(v);
  if (k == 16)
    return channel(v / 16, v % 16, n, skin);
  if (k == 18)
    return injury(v);
  if (k == 25)
    return quay(v, skin);
  if (k == 2)
    return groundArt(v, n, skin);
  if (k == 30 || k == 32)
    return weaponArt(v, n, k == 32);
  if (k == 31)
    return v >= 32 ? gearIcon(v) : partIcon(v);
  if (k == 33)
    return lettering();
  if (k == 36)
    return ironLamp(v);
  if (k == 37)
    return nightEdges();
  if (k == 35)
    return faceplate(v, n, skin);
  if (k == 34)
    return symbol(v);
  if (k == 24) {
    // Paved perimeter lane. Its shape matches the actual collision boundary.
    begin(298, 179);
    cairo_translate(ctx, 149, 3);
    cairo_matrix_t mat = {32, 19, -32, 19, 0, 0};
    cairo_transform(ctx, &mat);
    double w = v ? 5 : 4, h = v ? 4 : 5;
    U col = blend(places[skin].ground, ink, .47);
    rect(-.015, -.015, w + .03, h + .03, col);
    bool indoor = skin == 7 || skin == 11;
    bool quayEdge = skin == 10 || skin == 2;
    bool wild = skin == 1 || skin == 5 || skin == 8;
    patch(indoor ? 2 : skin == 5 ? 7 : wild ? (skin == 8 ? 8 : 5) : 1, 0, 0, w, h, .47);
    if (indoor) {
      rect(0, 0, w, h, places[skin].wall, .58);
      for (double i = 0; i < w; i++)
        rect(i, 0, .031, h, ink, .58);
      for (double i = 0; i < h; i++)
        rect(0, i, w, .031, ink, .58);
    }
    if (wild) {
      for (int i = 0; i < 85; i++) {
        double u = r(int(w * 32)) / 32., d = r(int(h * 32)) / 32.;
        ell(u, d, .05 + r(10) * .01, .04, skin == 8 ? 0xd2bb82 : 0xa49760, .46);
      }
    }
    if (quayEdge || skin == 3 || skin == 9) {
      cairo_save(ctx);
      if (!v) {
        cairo_matrix_t m = {0, 1, 1, 0, 0, 0};
        cairo_transform(ctx, &m);
      }
      for (double j : {.22, 3.67}) {
        rect(0, j, 5, .16, ink, .87);
        for (int k = 0; k < 20; k++)
          rect(k * .25, j, .12, .16, places[skin].edge, .88);
      }
      cairo_restore(ctx);
    }
    if (skin == 0 || skin == 12 || skin == 6)
      patch(0, 0, 0, w, h, .39);
    patina(wild ? 2 : indoor ? 1 : 0, w, h, .44);
    if (!wild && !quayEdge)
      for (int j = 0; j < 3; j++) {
        if (v)
          rect(j * 1.67, 1.92, 1.06, .068, places[skin].edge, .75);
        else
          rect(1.92, j * 1.67, .068, 1.06, places[skin].edge, .75);
      }
    if (v)
      rect(0, 0, w, .028, ink, .46);
    else
      rect(0, 0, .028, h, ink, .46);
    return finish(149, 3);
  }
  if (k == 20) {
    begin(124, 78);
    ell(58, 37, 27, 14, 0x341813, .62);
    for (int j = 0; j < 75; j++) {
      double a = j * 2.4, l = j < 41 ? r(22) : r(51);
      double x = 59 + cos(a) * l, y = 37 + sin(a) * l * .59;
      double rad = j < 41 ? 3 + r(9) : 1 + r(3);
      ell(x, y, rad, rad * .56, j % 3 ? 0x581615 : 0x38110d, j < 41 ? .65 : .83);
    }
    return finish(62, 39);
  }
  if (k == 19) {
    begin(192, 192);
    for (int i = 0; i < 35; i++) {
      double t = i * 2.4, d = r(45);
      glow(96 + cos(t) * d, 96 + sin(t) * d, 25 + r(22),
           v == 0   ? 0xc1d6d4
           : v == 1 ? 0x302e2b
                    : 0x542524,
           .16);
    }
    return finish(96, 96);
  }
  if (k == 22) {
    begin(256, 256);
    glow(128, 128, 127,
         v == 4   ? 0xff2822
         : v == 2 ? 0x80d9fc
         : v == 3 ? 0xff7027
         : v      ? 0xffac44
                  : 0xffdf85,
         1);
    return finish(128, 128);
  }
  if (k == 23) {
    begin(200, 128);
    ell(100, 64, 89, 53, 0x91efb7, .24);
    for (int j = 0; j < 48; j++) {
      double t = j * 6.283 / 48;
      ln(100 + 84 * cos(t), 64 + 50 * sin(t), 100 + 84 * cos(t + .088), 64 + 50 * sin(t + .088), 0xb2ffb1,
         3);
    }
    return finish(100, 64);
  }
  if (k == 21) {
    begin(94, 90);
    cairo_translate(ctx, 47, 59);
    ell(4, 5, 31, 12, ink, .43);
    cube(-.4, -.3, .8, .6, 16, v ? amber : 0x6e794d, 7, 2);
    ln(-21, -14, 2, 0, ink, 3);
    ln(2, 0, 21, -11, ink, 3);
    rect(-7, -15, 13, 8, ink);
    rect(-5, -13, 9, 4, v ? amber : 0xf7e1a3);
    glow(0, -12, 25, amber, .24);
    return finish(47, 59);
  }
  double w = v / 16, h = v % 16, ox = h * 32 + 48, oy = 157;
  begin((w + h) * 32 + 121, (w + h) * 19 + 202);
  cairo_translate(ctx, ox, oy);
  U cols[] = {0x994935, 0x495e68, 0x5e7165, 0x93613c};
  double dx = k == 10 ? 49 : k == 3 || k == 4 || k == 5 || k == 12 ? 38 : 17, dy = dx * .48;
  for (int j = 0; j < 4; j++) {
    double x = dx * (1. - j * .23), y = dy * (1. - j * .23);
    path({-h * 32, h * 19, 0, 0, w * 32, w * 19, w * 32 + x, w * 19 + y, (w - h) * 32 + x, (w + h) * 19 + y,
          -h * 32 + x, h * 19 + y},
         0x080809, 0, .15);
  }
  double cx = (w - h) * 16, cy = (w + h) * 9.5;
  if (k == 15 || k == 17)
    landmark(w, h, skin, n, k);
  else if (k == 13) {
    // Same two-by-two footprint as the original drum stacks.
    static constexpr int cargo[13][4] = {
      {4,5,11,7}, {4,5,12,4}, {11,4,5,7}, {10,3,10,7}, {4,5,7,11},
      {4,3,11,5}, {7,5,3,13}, {4,11,4,5}, {7,13,5,3}, {3,7,11,3},
      {13,7,3,11}, {7,5,11,7}, {5,15,7,5}
    };
    int id = cargo[skin][n % 4];
    if (id == 10 || id == 3)
      glow(cx, cy, 92, 0xd3580b, .62);
    foundry(id, cx, cy + 33, id == 15 ? 87 : 111, id == 10 || id == 15 ? 132 : id == 3 ? 111 : 87);
  }
  else if (k == 5)
    railcar(n, skin, cols[n]);
  else if (k == 10) {
    ell(2, 19, 23, 9, ink, .41);
    if (n == 2 || (skin == 5 && n % 2) || skin == 4)
      foundry(9, 0, 30, 136, 142);
    else
      tree(0, 20, 105 + n * 9, skin == 5 ? 3 : n);
  } else if (k == 11) {
    int variant = skin == 8 ? 3 : skin == 1 ? (n % 3) : skin == 5 ? 1 : n % 2;
    ell(0, 41, 53, 26, ink, .54);
    if (n == 0)
      foundry(12, 0, 71, 121, 94);
    else if (n == 2)
      foundry(skin == 8 ? 13 : 8, 0, 71, 107, 116);
    else
      crop(sheet(4), variant * 443.5 + 5, 451, 435, 429, -58, -31, 116, 115);
  } else if (k == 12) {
    if (n % 2)
      vessel(0, 76, 82, 86, skin == 3 ? 0x85513a : skin == 9 ? 0x998573 : 0x74807a, skin, n, true);
    else {
      foundry(skin == 3 ? 10 : 3, cx, cy + 65, 213, 206);
      glow(cx - 32, cy - 7, 56, 0xfc6305, .21);
    }
  } else if (k == 7 && w == 2 && h == 2) {
    foundry(n == 1 ? 4 : n == 2 ? 11 : 5, cx, cy + 30, 108, 87);
  } else if (k == 14)
    vehicle(skin, n, w, h);
  else if (k == 8 && skin == 11)
    wardBed(w, h, n);
  else if (k == 8 && skin == 7)
    retail(w, h, n);
  else if (k == 9 && skin == 12)
    fortify(w, h);
  else {
    cube(0, 0, w, h,
         k == 3             ? 61
         : k == 9           ? 22
         : k == 7 || k == 8 ? 32
                            : 54,
         k == 3   ? places[skin].wall
         : k == 7 ? 0x84684c
         : k == 8 ? moss
         : k == 9 ? slate
                  : cols[n % 4],
         k, skin, n);
    if (k == 7 || k == 8)
      overhead(skin, n, w, h);
  }
  // Tie dressing to solid cover so it inherits the existing occlusion fade.
  if (k == 3 && max(w,h) >= 4 && n == (skin % 4)) {
    bool end = max(w,h) <= 5;
    double x = end ? cx : (w > h ? cx + 48 : cx - 48);
    double y = cy - 60 + (end ? 0 : 29);
    foundry(end ? 14 : 8, x, y + 7, end ? 37 : 53, end ? 32 : 68);
  }
  if ((k == 4 || k == 5) && n != 2 && n != 3) {
    double top = cy - (k == 5 ? 73 : 54);
    foundry(n == 0 ? 2 : 12, cx, top + 12, n == 0 ? 55 : 78, n == 0 ? 94 : 49);
  }
  if (k == 9 && max(w,h) >= 4 && n == 1)
    foundry(skin == 12 ? 2 : 14, cx, cy - 17, 47, skin == 12 ? 81 : 36);
  return finish(ox, oy);
}
