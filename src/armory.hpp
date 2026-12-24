// Local weapon coordinates, shared between the workbench and the inventory.
namespace armory {
constexpr U black = 0x101315, iron = 0x353a3d, silver = 0xa2abad, brass = 0xb08745, walnut = 0x94502d;
static void metal(double x, double y, double w, double h, U c) {
  if (w <= 0 || h <= 0)
    return;
  cairo_save(ctx);
  cairo_rectangle(ctx, x, y, w, h);
  cairo_clip(ctx);
  auto *g = cairo_pattern_create_linear(x, y, x, y + h);
  stop(g, 0, blend(c, ice, .64));
  stop(g, .09, blend(c, ice, .16));
  stop(g, .32, c);
  stop(g, .75, blend(c, black, .48));
  stop(g, .94, black);
  stop(g, 1, blend(c, steel, .6));
  cairo_set_source(ctx, g);
  cairo_paint(ctx);
  cairo_pattern_destroy(g);
  cairo_restore(ctx);
}
static void screw(double x, double y, double d = 3) {
  ell(x, y + .6, d + .9, d + .9, silver, .54);
  ell(x, y, d + .7, d + .7, black);
  ell(x, y - .5, d * .86, d * .8, iron);
  ln(x - d * .6, y + .4, x + d * .6, y - .8, black, 1.3);
}
static void rail(double x, double y, double w) {
  metal(x, y, w, 7, iron);
  for (int i = 0; i < w - 6; i += 8)
    metal(x + i, y - 3, 5, 5, 0x5b605e);
}
static void optic(bool scope) {
  if (scope) {
    metal(-55, -33, 110, 18, iron);
    for (int x : {-51, 18}) {
      metal(x, -36, 12, 31, iron);
      metal(x - 6, -10, 26, 9, iron);
      screw(x + 5, -6, 2);
    }
    metal(-83, -40, 33, 32, iron);
    metal(43, -43, 41, 38, iron);
    for (int x : {-75, -71, -68, -65, -62, 48, 52, 56, 60, 64, 68, 72, 76})
      rect(x, -39, 2, 30, black, .46);
    metal(-18, -39, 23, 30, iron);
    metal(-18, -47, 23, 9, slate);
    screw(-7, -24, 8);
    rect(81, -39, 3, 26, 0xdd8443);
  } else {
    path({-22, -3, -22, -16, -17, -20, -12, -39, 9, -39, 19, -20, 22, -4}, black);
    path({-16, -19, -10, -36, 6, -36, 12, -18}, 0x536970);
    ln(9, -36, 15, -19, 0xed6c35, 2);
    metal(-23, -17, 47, 14, 0x565757);
    metal(-25, -5, 51, 5, iron);
    screw(-7, -10);
    screw(13, -10, 2);
  }
}
static void muzzle(bool can, double x) {
  metal(x - 10, -10, 17, 20, iron);
  metal(x, -13, can ? 83 : 43, 26, can ? 0x424749 : 0x797c76);
  for (int i = 0; i < (can ? 6 : 3); i++)
    rect(x + 4 + i * (can ? 3 : 12), -10, can ? 1.8 : 7, can ? 20 : 16, black, .79);
  if (can) {
    metal(x + 74, -12, 7, 24, iron);
    mark(x + 29, 4, 7, "S  /  09", silver, 2);
  }
}
static void under(bool laser) {
  if (laser) {
    metal(-24, 0, 51, 18, slate);
    metal(20, 1, 10, 16, iron);
    screw(-14, 7);
    rect(28, 4, 2, 7, red);
  } else {
    path({-19, 1, 14, 1, 11, 52, 6, 57, -14, 57, -16, 53, -9, 18}, black);
    metal(-21, 0, 37, 13, iron);
    screw(-11, 6);
    for (int i = 0; i < 7; i++)
      metal(-10 - i * .6, 13 + i * 5, 19, 5, 0x3c3e38);
  }
}
static void stock(bool wire, U c) {
  metal(8, 10, 185, 19, iron);
  if (wire) {
    path({186, 23, 22, 64, 8, 64, 8, 0, 25, 0, 116, 7}, black, 8);
    path({186, 21, 22, 61, 6, 61, 6, 0, 25, 0, 116, 7}, silver, 2);
    metal(0, -5, 12, 76, iron);
    return;
  }
  path({0, 0, 98, 0, 120, 8, 137, 35, 77, 41, 26, 71, 0, 71}, black);
  path({6, 2, 97, 2, 117, 10, 128, 32, 74, 37, 24, 67, 6, 67}, c);
  metal(0, -2, 12, 76, iron);
  metal(12, 1, 88, 16, c);
  if (c != walnut) {
    path({26, 28, 84, 28, 30, 56}, black);
    path({29, 31, 69, 31, 32, 49}, iron);
    rect(87, 20, 20, 5, black);
    screw(18, 22);
    screw(102, 30);
  } else
    for (int i = 0; i < 10; i++)
      ln(14, 15 + r(40), 65 + r(38), 18 + r(13), black, 1, .24);
  for (int j = 0; j < 6; j++)
    rect(1, j * 11 + 5, 6, 2, black);
}
static void mag(bool box, bool pull, int h, U c) {
  if (box) {
    metal(-5, 0, 76, h, 0x67634b);
    rect(0, 6, 66, h - 10, moss);
    metal(-5, h - 7, 77, 8, iron);
  } else {
    path({0, 0, 43, 0, 47., h * .50, 62., h - 6., 19., h + 2., 6., h * .59}, black);
    for (int j = 0; j < 5; j++) {
      double x = 6 + j * 8;
      path({x, 0, x + 5., h * .55, x + 17., h - 5. - j * 1.4}, c, 6);
      path({x - 2., 0, x + 3., h * .55, x + 15., h - 5. - j * 1.4}, silver, 1, .43);
    }
    ln(16, h, 64, h - 8, black, 7);
    ln(16, h - 3, 64, h - 11, silver, 1, .55);
  }
  if (pull) {
    rect(10, h - 22, 50, 13, 0xb48a53);
    path({22., h - 12., 32., h + 8., 50., h + 6., 54., h - 10.}, brass, 5);
  }
}
static void weather() {
  cairo_save(ctx);
  cairo_set_operator(ctx, CAIRO_OPERATOR_ATOP);
  patch(3, 0, 0, 740, 265, .18);
  for (int j = 0; j < 1450; j++) {
    int x = r(720), y = r(255);
    ln(x, y, x + 1 + r(6), y - r(2), j % 3 ? black : ice, .7, .18);
  }
  cairo_restore(ctx);
}
static void draw(int id, int mask) {
  bool pistol = id < 2, small = id == 2 || id == 6, pump = id == 3, bolt = id == 7, support = id == 8;
  U body[] = {0x333d45, 0x757876, 0x40474a, 0x494544, 0xa58b62,
              0x41464b, 0x626c66, 0x514f47, 0x676d4e, 0x69715c};
  U c = body[id], trim = (id == 5 || bolt || pump || id == 1) ? walnut : c;
  int end[] = {440, 440, 510, 642, 584, 611, 508, 658, 631, 651};
  double e = end[id] + (mask & 1024 ? 36 : mask & 2048 ? -33 : 0);
  double len = e + (mask & 4 ? 83 : mask & 8 ? 43 : 15) - (pistol ? 212 : 30);
  double sc = min(pistol ? 1.34 : 1.09, 667. / len);
  cairo_translate(ctx, 360, 123);
  cairo_scale(ctx, sc, sc);
  cairo_translate(ctx, -(pistol ? 212 : 30) - len / 2, -118);
  // Trigger guard, grip and curved or box magazine.
  if (!pump && !pistol) {
    cairo_save(ctx);
    cairo_translate(ctx, 326, 126);
    if (small)
      cairo_scale(ctx, .65, 1);
    mag(support, mask & 128, mask & 64 ? 104 : bolt ? 34 : small ? 87 : 78, iron);
    cairo_restore(ctx);
  }
  path({241, 115, 290, 126, 258, 201, 212, 197, 218, 188}, black);
  path({245, 132, 279, 134, 254, 195, 221, 191}, trim);
  for (int j = 0; j < 12; j++)
    ln(245 - j * 1.7, 141 + j * 4, 272 - j * 1.7, 145 + j * 4, black, 2, .55);
  screw(240, 187);
  screw(256, 143);
  if (pistol && (mask & 192)) {
    metal(211, 195, 45, mask & 64 ? 20 : 8, iron);
    if (mask & 128)
      rect(211, 200, 44, 6, brass);
  }
  path({274, 148, 280, 154, 317, 154, 328, 139, 325, 122}, black, 5);
  path({291, 127, 292, 141, 301, 147}, iron, 4);
  if (!pistol) {
    cairo_save(ctx);
    cairo_translate(ctx, 31, 87);
    stock(mask & 512 || (small && !(mask & 256)), mask & 256 ? 0x474c45 : trim);
    cairo_restore(ctx);
    metal(169, 91, 74, 23, iron);
    for (int j = 0; j < 3; j++) {
      metal(171 + j * 13, 91, 7, 23, iron);
      rect(171 + j * 13, 103, 2, 10, black);
    }
    for (int i = 0; i < 5; i++)
      metal(218 + i * 4, 88, 3, 30, slate);
    metal(355, 90, e - 343, 13, iron);
    metal(e - 11, 86, 26, 20, iron);
    double front = min(e - 38, small ? 448. : bolt ? 467. : pump ? 501. : 523.);
    if (!pump && !bolt) {
      metal(374, 81, front - 374, 43, trim);
      rail(376, 76, front - 376);
      rail(390, 120, front - 394);
      for (int u = 388; u < front - 17; u += 20) {
        metal(u, 90, 15, 8, iron);
        rect(u + 1, 91, 13, 5, black);
        rect(u, 105, 14, 6, black);
        ln(u, 111, u + 13, 111, silver, .7);
      }
      metal(front - 10, 80, 9, 47, iron);
      path({front - 12, 81, front - 6, 59, front + 1, 59, front + 4, 95}, black);
      rect(front - 5, 54, 4, 11, silver);
    } else {
      if (pump)
        metal(349, 112, 224, 13, iron);
      metal(348, 102, front - 340, 34, walnut);
      if (pump)
        for (int j = 360; j < front; j += 8)
          rect(j, 105, 4, 28, black, .54);
    }
  }
  double x = pistol ? 216 : 231, w = pistol ? 224 : 148;
  metal(x, 82, w, pistol ? 34 : 45, c);
  if (!pistol)
    rail(x, 76, w);
  else {
    metal(222, 113, 179, 14, iron);
    metal(221, 75, 14, 7, iron);
    metal(427, 75, 6, 7, iron);
  }
  path({x, 113, x + w * .65, 115, x + w * .64, 132, 246, 131, 230, 119}, pistol ? iron : c);
  if (!pistol)
    metal(321, 112, 58, 28, c);
  metal(x + 53, 89, 73, 14, black);
  metal(x + 78, 90, 42, 10, 0x6b6d6b);
  for (int j = 0; j < 7; j++)
    ln(x + 9 + j * 4, 88, x + 6 + j * 4, 107, black, 2, .68);
  for (int j : {251, 276, 303, 318, 355})
    screw(j, 118, 2.6);
  ln(247, 125, 312, 125, silver, 1, .59);
  rect(270, 109, 16, 3, black);
  rect(280, 111, 3, 2, red);
  screw(297, 126, 2.5);
  if (!pistol)
    mark(326, 132, 7, "CF  3928", ice, 2);
  if (support)
    path({323, 78, 323, 55, 430, 55, 430, 78}, black, 9);
  if (bolt) {
    ln(274, 97, 301, 134, steel, 6);
    screw(302, 135, 8);
  }
  if (mask & 3) {
    cairo_save(ctx);
    cairo_translate(ctx, pistol ? 251 : 308, pistol ? 83 : 77);
    optic(mask & 2);
    cairo_restore(ctx);
  }
  if (mask & 12) {
    cairo_save(ctx);
    cairo_translate(ctx, e, 96);
    muzzle(mask & 4, 0);
    cairo_restore(ctx);
  }
  if (mask & 48) {
    cairo_save(ctx);
    cairo_translate(ctx, 415, pump ? 132 : 125);
    under(mask & 32);
    cairo_restore(ctx);
  }
}
} // namespace armory
static Texture weaponArt(int id, int mask, bool compact) {
  const double ratio = compact ? .25 : 1.5;
  begin(720 * ratio, 256 * ratio);
  cairo_scale(ctx, ratio, ratio);
  cairo_save(ctx);
  armory::draw(id, mask);
  cairo_restore(ctx);
  armory::weather();
  auto t = finish();
  t.w = 720;
  t.h = 256;
  t.ox = 360;
  t.oy = 128;
  return t;
}
static Texture partIcon(int id) {
  using namespace armory;
  begin(144, 144);
  cairo_save(ctx);
  cairo_translate(ctx, 72, 72);
  if (id < 20) {
    int type = (id - 10) / 2;
    int h[] = {55, 62, 76, 94, 110};
    for (int j = -1; j <= 1; j++) {
      cairo_save(ctx);
      cairo_translate(ctx, 33 * j, j * 4);
      cairo_rotate(ctx, -.22 + j * .12);
      const int y = -h[type] / 2;
      U c = type == 2 ? (id % 2 ? moss : red) : brass;
      if (type != 2) {
        path({-10., y + 9., -6., y - 7., 0., y - 14., 6., y - 7., 10., y + 9.}, id % 2 ? iron : 0xba6c3f);
        ln(-4, y - 5, -4, y + 6, ice, 2, .71);
      }
      metal(-11, y + 4, 22, h[type] - 7, c);
      rect(-9, y + 4, 4, h[type] - 8, ice, .38);
      rect(-12, -y - 12, 24, 9, brass);
      rect(-13, -y, 26, 4, silver);
      if (id % 2)
        rect(-11, y + 6, 22, 7, 0x292e2b);
      cairo_restore(ctx);
    }
  } else {
    cairo_rotate(ctx, -.33);
    if (id < 22) {
      double sc = id == 21 ? .77 : 1.9;
      cairo_scale(ctx, sc, sc);
      cairo_translate(ctx, 0, 21);
      optic(id == 21);
    } else if (id < 24) {
      cairo_scale(ctx, 1.49, 1.49);
      muzzle(id == 22, id == 22 ? -38 : -18);
    } else if (id < 26) {
      cairo_scale(ctx, 1.7, 1.7);
      cairo_translate(ctx, 0, id == 24 ? -25 : -6);
      under(id == 25);
    } else if (id < 28) {
      cairo_translate(ctx, -30, -50);
      mag(false, id == 27, 98, slate);
    } else if (id < 30) {
      cairo_scale(ctx, .72, .72);
      cairo_translate(ctx, -88, -36);
      stock(id == 29, moss);
    } else {
      int w = id == 30 ? 130 : 96;
      metal(-w / 2, -10, w, 20, slate);
      metal(-w / 2, -17, 33, 34, iron);
      metal(w / 2 - 16, -13, 16, 26, iron);
    }
  }
  cairo_restore(ctx);
  weather();
  return finish(72, 72);
}
