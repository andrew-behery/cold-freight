// Local paintings baked once per district. Horizontal coordinates are in
// cells. Vertical faces, handrails and lights are in projected pixels.
static void floorPlane(double lift = 0) {
  cairo_matrix_t m = {1, 19. / 32, -1, 19. / 32, 0, -lift};
  cairo_transform(ctx, &m);
}
static Texture channel(double w, double h, int n, int z) {
  double ox = h * 32 + 3;
  begin((w + h) * 32 + 6, (w + h) * 19 + 6);
  cairo_translate(ctx, ox, 3);
  floorPlane();
  w *= 32;
  h *= 32;
  cairo_rectangle(ctx, 0, 0, w, h);
  cairo_clip(ctx);
  bool hot = z == 3;
  U c = hot ? 0xa43016 : z == 5 ? 0x304134 : z == 2 ? 0x1b354b : 0x173538;
  rect(0, 0, w, h, c);
  patch(hot ? 3 : 6, 0, 0, w, h, hot ? .27 : .56);
  if (w < h) {
    cairo_matrix_t m = {0, 1, 1, 0, 0, 0};
    cairo_transform(ctx, &m);
    swap(w, h);
  }
  for (int j = 0; j < w * 1.35; j++) {
    double x = r(int(w)), y = r(int(h));
    double l = 2 + r(15);
    ln(x, y, x + l, y - l, j % 5 == 0 ? (hot ? 0xffcc43 : ice) : ink, .35 + r(2), hot ? .38 : .22);
  }
  if (hot) {
    gradient(0, 0, 0, h * .36, ink, 0xff6306, .91, .54);
    gradient(0, h, 0, h * .64, ink, 0xff9700, .95, 0);
    for (int j = 0; j < 18; j++) {
      double x = r(int(w)), y = 14 + r(int(h) - 28);
      glow(x, y, 14 + r(38), 0xff9d16, .74);
      ln(x, y, x - 14, y + r(6), 0xffef9a, 2, .91);
    }
  } else {
    gradient(0, 0, 0, 16, ink, ink, .74, 0);
    for (int i = 0; i < 8; i++) {
      int x = r(int(w));
      for (int j = 0; j < 24; j++) {
        int u = x + r(17), v = r(int(h * .6));
        ln(u, v, u - 4 - r(7), v + 4 + r(7), i % 2 ? amber : 0x82e4df, 1.6, .25);
      }
    }
  }
  for (double y : {0., h - 5}) {
    rect(0, y, w, 5, ink, .9);
    if (z == 5) {
      for (int i = 0; i < w; ++i) {
        int x = r(int(w));
        ln(x, y, x + r(16), y - r(14), i % 3 ? 0x818246 : 0xb19c68, 1.5, .85);
      }
    } else {
      rect(0, y, w, 2, ice, .4);
      for (int j = 0; j < w; j += 13)
        rect(j, y, 6, 5, hot || z == 2 ? amber : 0x98ddd6, .69);
    }
  }
  if (hot) {
    for (int j = 8; j < w; j += 39) {
      rect(j, 0, 6, h, ink, .85);
      rect(j + 1, 0, 2, h, 0x874835);
      rect(j + 5, 0, 1, h, amber);
    }
  }
  if (z == 10) {
    for (double x : {2., w - 6}) {
      rect(x, 0, 5, h, ink, .8);
      for (int j = 0; j < h; j += 9)
        rect(x, j, 3, 4, 0x78a399);
    }
  }
  (void)n;
  return finish(ox, 3);
}
// Stacked tree trunks, pipes and cut steel, with shaded circular ends.
static void stock(double w, double h, int z, int n) {
  cairo_save(ctx);
  if (h > w) {
    cairo_scale(ctx, -1, 1);
    swap(w, h);
  }
  bool wood = z == 1;
  double rad = wood ? 7 : 5;
  for (int layer = 0; layer < 3; layer++) {
    for (double y = rad + layer * rad; y < h * 32 - rad * layer; y += rad * 2) {
      double x = 32 * w - r(6), height = (layer * 1.76 + 1) * rad;
      double a = -y, b = y * 19 / 32 - height;
      U c = wood ? (r(2) ? 0x65432f : 0x826041) : layer == 1 ? 0xad5a2d : 0x506568;
      ln(a, b, a + x, b + x * 19 / 32, ink, rad * 2 + 2);
      ln(a, b, a + x, b + x * 19 / 32, c, rad * 2);
      ln(a, b - rad * .5, a + x, b + x * 19 / 32 - rad * .5, wood ? 0xb79572 : ice, 2, .53);
      if (wood) {
        for (int j = 0; j < x; j += 3) {
          double v = b + j * 19 / 32. + r(11) - 5;
          double d = min(x - j, 2. + r(16));
          ln(a + j, v, a + j + d, v + d * .594, r(3) ? 0x1b1511 : 0xc6b297, 1 + r(2), .48);
        }
      }
      for (int j = 0; j < x - 2; j += wood ? 61 : 46) {
        double t = b + j * 19 / 32;
        ln(a + j, t - rad, a + j - 4, t + rad * .66, ink, 4, .74);
        if (!wood)
          ln(a + j - 2, t - rad, a + j - 6, t + rad * .66, steel, 2);
      }
      ell(a + x, b + x * 19 / 32, rad * .9, rad, ink);
      ell(a + x, b + x * 19 / 32, rad * .8, rad * .9, wood ? 0xc39462 : steel);
      ell(a + x, b + x * 19 / 32, rad * .57, rad * .63, wood ? 0x935f3e : ink);
      if (wood)
        ell(a + x, b + x * 19 / 32, rad * .44, rad * .45, 0xc89152);
    }
  }
  if (!wood) {
    double x = w * 14, y = w * 9 - 36;
    rect(x - 4, y - 15, 8, 20, ink);
    ell(x, y - 16, 12, 8, ink);
    ell(x, y - 17, 11, 7, red);
    ell(x, y - 17, 8, 5, 0x483630);
    ln(x - 10, y - 17, x + 10, y - 17, red, 2);
    ln(x, y - 22, x, y - 12, red, 2);
    if (n % 2)
      glow(x, y - 17, 22, red, .35);
  }
  cairo_restore(ctx);
}
static void landmark(double w, double h, int z, int n, int k) {
  double x = 16 * (w - h), y = 9.5 * (w + h);
  auto shift = [&](double l) { cairo_translate(ctx, 0, -l); };
  switch (z) {
  case 0: // Signal relays beside the switch points.
    if (k == 17) {
      cube(0, 0, w, h, 34, 0x455655, 4, z);
      break;
    }
    cube(0, 0, w, h, 21, 0x60574c, 9, z);
    for (double i = 0; i < h - .5; i += 4.7) {
      double a = 4 - i * 32, b = 14 + i * 19;
      ln(a, b - 12, a, b - 95, ink, 6);
      ln(a - 2, b - 12, a - 2, b - 95, steel, 2);
      rect(a - 9, b - 120, 18, 32, ink);
      rect(a - 10, b - 122, 20, 3, ice);
      ell(a, b - 112, 5, 5, 0xff4925);
      ell(a, b - 99, 5, 5, 0x394446);
      glow(a, b - 112, 25, 0xff2810, .8);
      for (int j = 0; j < 4; j++)
        rect(a - 3, b - 32 - j * 11, 6, 5, amber);
    }
    break;
  case 1:
  case 9:
    stock(w, h, z, n);
    break;
  case 2: { // Cable drum, line guides and dock crane jib.
    cube(0, 0, w, h, 15, 0x57493c, 9, z);
    bool boom = n % 2 == 0;
    if (boom) {
      for (double d : {-1., 1.}) {
        ln(x + d * 23, y - 14, x + d * 9, y - 102, ink, 10);
        ln(x + d * 23, y - 14, x + d * 9, y - 102, 0xa16532, 6);
      }
      for (int j = 0; j < 5; j++)
        ln(x - 18 + j * 2, y - 26 - 15 * j, x + 18 - j * 2, y - 41 - 15 * j, steel, 3);
      ln(x - 50, y - 124, x + 35, y - 90, ink, 13);
      ln(x - 50, y - 125, x + 35, y - 91, 0xc38b40, 8);
      ln(x - 48, y - 125, x - 48, y - 70, ink, 2);
      ell(x - 48, y - 68, 4, 7, amber);
      ln(x - 48, y - 70, x - 43, y - 63, ink, 3);
    }
    for (int i = -20; i <= 20; i += 3) {
      ell(x + i, y + i * .45 - 26, 15, 18, ink);
      ell(x + i, y + i * .45 - 27, 14, 17, i % 3 ? 0x6e7975 : steel);
    }
    ell(x + 22, y - 17, 16, 21, ink);
    ell(x + 22, y - 17, 14, 19, 0xa9682b);
    ell(x + 22, y - 17, 9, 13, slate);
    ell(x + 22, y - 17, 5, 8, ink);
    break;
  }
  case 3: { // Firebrick furnace with a throat full of glowing billets.
    cube(0, 0, w, h, 15, 0x473632, 9, z);
    shift(15);
    cube(.1, .1, w - .2, h - .2, 70, 0x813d28, 4, z, n);
    shift(70);
    for (double i : {.7, w - .7}) {
      vessel((i - .7) * 32, (i + .7) * 19, 22, 50, 0x653e37, z, n, false);
      ln((i - .7) * 32 - 16, (i + .7) * 19 - 49, (i - .7) * 32 + 14, (i + .7) * 19 - 49, amber, 3);
    }
    shift(-70);
    cairo_save(ctx);
    cairo_translate(ctx, -32 * (h - .1), 19 * (h - .1));
    cairo_matrix_t m = {1, 19. / 32, 0, 1, 0, 0};
    cairo_transform(ctx, &m);
    double l = 32 * w;
    rect(7, -60, l - 14, 55, ink);
    rect(12, -54, l - 24, 43, 0xb7310e);
    rect(14, -44, l - 28, 29, 0xff8516);
    rect(14, -31, l - 28, 15, 0xffef97);
    for (int i = 12; i < l - 12; i += 10)
      rect(i, -56, 4, 47, 0x451e14, .86);
    glow(l * .5, -23, 102, 0xff5600, .71);
    stripe(5, -70, l - 12, 8, amber);
    cairo_restore(ctx);
    break;
  }
  case 4: {
    if (k == 17) {
      // A dry fountain in the turning circle. Broken tile, fallen leaves.
      for (int j = 0; j < 23; j++)
        ell(x, y - j, 84, 50, j % 15 == 0 ? 0x584d3d : 0x867867);
      ell(x, y - 23, 85, 50, 0xc3b8a0);
      ell(x, y - 23, 75, 42, 0x393e37);
      ell(x, y - 19, 73, 38, 0x536861);
      for (int j = 0; j < 90; j++) {
        double a = r(62), b = r(62);
        ell(x + a - b, y - 19 + .52 * (a + b - 62), 3, 1, j % 2 ? amber : ice, .35);
      }
      ell(x, y - 22, 23, 13, ink);
      for (int j = 0; j < 26; j++)
        ell(x, y - 23 - j, 14, 8, 0x8b8075);
      for (int j = 0; j < 12; j++)
        ell(x, y - 49 - j, 23 + j, 14 + .5 * j, 0xb5a487);
      ell(x, y - 61, 29, 15, 0x524e44);
      foundry(8, x, y - 52, 91, 113);
      foundry(14, x - 42, y + 8, 55, 39);
      break;
    }
    // Concrete fire stair, painted blue balusters.
    cube(0, 0, w, h, 11, 0x9b9185, 0, z);
    for (int j = 0; j < 8; j++)
      cube(0, j * .25, w, .25, 65 - j * 7, 0x9e9486, 0, z);
    for (double a : {0., w * 32}) {
      for (int i = 0; i <= 8; i++) {
        double u = a - i * 8, v = (a + i * 8) * 19 / 32 - 65 + 7 * i;
        ln(u, v, u, v - 19, 0x264356, 2);
      }
      ln(a, a * 19 / 32 - 85, a - 64, a * 19 / 32 + 9, 0x244659, 4);
    }
    break;
  }
  case 5: { // Broad reed clumps, snapped pylons and abandoned fishing nets.
    for (int i = 0; i < 110; i++) {
      double u = r(int(w * 32)), v = r(int(h * 32)), a = u - v, b = (u + v) * 19 / 32, l = r(30) + 9;
      ell(a, b, 7, 3, ink, .46);
      ln(a, b, a - 8, b - l, i % 2 ? 0x657039 : 0x85804b, 2);
      if (i % 4 == 0)
        ln(a - 8, b - l, a - 9, b - l - 8, i % 3 ? 0x5b3a20 : 0xd5b26c, 3);
    }
    for (double u : {x - 7, x + 7}) {
      rect(u - 5, y - 36, 10, 43, 0x372b1e);
      rect(u - 4, y - 36, 4, 39, 0x856641);
      rect(u - 5, y - 32, 10, 6, 0xbfb08d);
      ell(u, y - 36, 5, 3, 0xbe9e6a);
    }
    break;
  }
  case 6: { // Uplink dish, radial supports and feed horn.
    cube(0, 0, w, h, 18, slate, 9, z);
    mast(x + 17, y - 18, 127, false);
    ln(x, y - 16, x, y - 75, ink, 18);
    ln(x - 4, y - 16, x - 4, y - 75, steel, 7);
    cairo_save(ctx);
    cairo_translate(ctx, x - 5, y - 79);
    cairo_rotate(ctx, -.55);
    ell(2, 9, 68, 38, 0x263849);
    ell(0, 0, 69, 40, ice);
    ell(0, 0, 66, 37, 0x6c8193);
    ell(-2, 4, 59, 32, 0x99abb4);
    for (int j = 0; j < 18; j++) {
      double t = j * 6.283 / 18.;
      ln(0, 4, 66 * cos(t), 37 * sin(t), 0x42556a, 1, .69);
    }
    ell(0, 2, 13, 8, slate);
    for (double i : {-55., 0., 55.})
      ln(i, i == 0 ? 34 : -14, 0, -53, ink, 2);
    rect(-6, -59, 12, 13, slate);
    rect(-5, -58, 10, 4, red);
    cairo_restore(ctx);
    break;
  }
  case 7: { // Enamel directory kiosks with backlit wraparound panels.
    cube(0, 0, w, h, 15, 0x373d3c, 0, z);
    shift(15);
    cube(.2, .2, w - .4, h - .4, 56, 0x296c68, 0, z);
    shift(56);
    cube(0, 0, w, h, 8, 0x162a30, 0, z);
    for (int side : {-1, 1}) {
      cairo_save(ctx);
      cairo_translate(ctx, x, y + 9.5 * (w + h) - 4);
      cairo_matrix_t m = {1, -side * 19. / 32, 0, 1, 0, 0};
      cairo_transform(ctx, &m);
      double a = side < 0 ? -53 : 4;
      U neon = n % 2 ? 0xffac75 : 0x7ffae0;
      rect(a, 6, 49, 49, ink);
      rect(a + 3, 9, 43, 43, 0x264747);
      mark(a + 9, 32, 21, n % 2 ? "A7" : "01", neon);
      for (int j = 0; j < 3; j++)
        rect(a + 9, 37 + j * 4, 25 + j % 2 * 7, 2, neon, .7);
      rect(a, 4, 49, 2, neon);
      glow(a + 25, 15, 50, neon, .34);
      cairo_restore(ctx);
    }
    break;
  }
  case 8: {
    if (k == 17) {
      cube(0, 0, w, h, 29, 0x705034, 9, z);
      shift(29);
      floorPlane();
      double a = 32 * w, b = 32 * h;
      rect(0, 0, a, b, 0x25282a);
      for (int j = 0; j < a; j += 14) {
        rect(j, 0, 4, b, ink);
        rect(j + 1, 0, 3, b, steel);
      }
      for (int j = 0; j < 64; j++) {
        double u = 7 + r(a - 14), v = 11 + r(b - 22);
        ell(u, v, 7, 5, ink);
        ell(u - 1, v - 2, 6, 4, j % 2 ? 0x897357 : 0xb3a490);
      }
      for (double v : {0., b - 5})
        stripe(0, v, a, 6, amber);
      break;
    }
    // Stratified limestone, survey stakes at the drop.
    double ht = 0;
    for (int l = 0; l < 5; l++) {
      double d = .038 * l;
      cube(d, d, w - d * 2, h - d * 2, 12, l % 2 ? 0xab8c64 : 0xc1ad8c, 0, z);
      shift(12);
      ht += 12;
    }
    cairo_save(ctx);
    floorPlane();
    patch(8, 7, 7, w * 32 - 14, h * 32 - 14, .76);
    for (int j = 0; j < w * 7; j++) {
      double a = 9 + r(int(w * 32 - 18)), b = 9 + r(int(h * 32 - 18));
      ln(a, b, a + 4, b - 3, ink, 2, .34);
    }
    cairo_restore(ctx);
    if (n % 2) {
      rect(0, 10, 4, ht * .5, 0xb3341c);
      rect(0, 10, 18, 8, 0xff7821);
    }
    break;
  }
  case 10: { // Lock mechanism, toothed wheel and rack.
    cube(0, 0, w, h, 31, 0x436763, 9, z);
    shift(31);
    if (w == 2 && h == 2 && n % 2) {
      foundry(13, x, y + 23, 88, 75);
      break;
    }
    for (double i = 0.25; i < h; i += 1.4) {
      double a = 16 - 32 * i, b = 24 + 19 * i;
      rect(a - 9, b - 25, 18, 22, slate);
      ell(a, b - 18, 21, 13, ink);
      ell(a, b - 21, 20, 12, 0x976042);
      ell(a, b - 21, 15, 9, slate);
      for (int j = 0; j < 12; j++) {
        double t = j * 6.283 / 12;
        ln(a + 18 * cos(t), b - 21 + 10 * sin(t), a + 23 * cos(t), b - 21 + 14 * sin(t), steel, 4);
      }
      ell(a, b - 24, 7, 4, amber);
    }
    break;
  }
  case 11:
    if (k == 17) {
      // Decontamination pods with recessed glass and two independent feeds.
      cube(0, 0, w, h, 23, 0x42555d, 0, z);
      shift(23);
      for (double offset : {.12, 2.55}) {
        cube(.1, offset, 1.8, 2.3, 29, 0x739da1, 0, z);
        cairo_save(ctx);
        floorPlane(29);
        cairo_translate(ctx, 3, offset * 32);
        rect(0, 0, 57, 74, 0xabc7cd);
        rect(4, 5, 49, 64, slate);
        rect(7, 7, 43, 59, 0x26525f);
        ell(29, 35, 17, 26, 0x367886);
        path({8, 36, 39, 7, 49, 7, 49, 13, 8, 51}, ice, 0, .36);
        rect(9, 58, 22, 4, 0x87ffff);
        glow(21, 60, 46, 0x36defb, .63);
        cairo_restore(ctx);
      }
      break;
    }
    cube(0, 0, w, h, 54, 0xd5dfdb, 0, z);
    rect(-15, -49, 30, 32, ink);
    rect(-13, -47, 26, 28, 0x1f474f);
    path({-12, -34, -7, -34, -3, -39, 0, -24, 3, -36, 6, -34, 12, -34}, 0x7dffe7, 1.6);
    glow(0, -30, 38, 0x32e1ff, .43);
    rect(-8, -11, 16, 15, red);
    rect(-5, -5, 10, 3, ice);
    rect(-1, -8, 3, 9, ice);
    break;
  case 12: { // Reinforced pillbox, recessed firing slit and barrels.
    cube(0, 0, w, h, 46, 0x545942, 0, z);
    shift(46);
    for (int dir : {-1, 1}) {
      cairo_save(ctx);
      cairo_translate(ctx, (w - h) * 32, (w + h) * 19);
      cairo_matrix_t m = {1, -dir * 19. / 32, 0, 1, 0, 0};
      cairo_transform(ctx, &m);
      double len = (dir == 1 ? h : w) * 32;
      rect(dir == 1 ? 7 : -len + 7, 5, len - 14, 11, ink);
      for (int j = 0; j < len - 24; j += 18)
        rect(dir * (j + 14), 6, 3, 9, steel, .56);
      cairo_restore(ctx);
    }
    cube(-.1, -.1, w + .2, h + .2, 12, 0x464e45, 0, z);
    ell(x, y - 12, 31, 18, ink);
    ell(x, y - 18, 30, 17, 0x4a5245);
    ln(x, y - 19, x - 60, y + 13, ink, 9);
    ln(x, y - 21, x - 60, y + 11, 0x79816a, 5);
    for (int i = 0; i < 7; i++)
      ell(x + r(40) - 20, y - 24 + r(14), 12, 6, 0xc5d2d0, .5);
    break;
  }
  }
}

// Half-resolution edge masks. The aim area is fully transparent.
static Texture injury(int hit) {
  begin(720, 405);
  for (double x : {0., 720.})
    for (double y : {0., 405.}) {
      cairo_save(ctx);
      cairo_translate(ctx, x, y);
      cairo_scale(ctx, x ? -1. : 1., y ? -.8 : .8);
      auto *g = cairo_pattern_create_radial(0, 0, 0, 0, 0, hit ? 341 : 307);
      stop(g, 0, 0x460008, .99);
      stop(g, .28, hit ? 0xee250f : 0x92000b, .82);
      stop(g, .56, 0xb70b12, .39);
      stop(g, .84, 0xa70d08, .09);
      stop(g, 1, 0x8b0714, 0);
      cairo_set_source(ctx, g);
      cairo_paint(ctx);
      cairo_pattern_destroy(g);
      for (int i = 0; i < 38; i++) {
        double u = r(217), v = r(180), a = 1. - hypot(u, v) / 230;
        if (a < .15)
          continue;
        glow(u, v, 10 + r(38), 0x640004, .42 * a);
        if (i % 3 == 0) {
          double l = 1 + r(8) * a;
          ell(u, v, l, l * 1.3, 0x4d0002, .65 * a);
          ell(u + 1, v - 1, l * .65, l * .78, 0xbe1a17, .58 * a);
          for (int j = 0; j < 4; j++)
            ell(u + r(20) - 10, v + r(27) - 10, .8, 1.1, 0x5e0000, .57 * a);
        }
      }
      cairo_restore(ctx);
    }
  for (double v : {0., 405.})
    gradient(0, v, 0, v == 0 ? 38 : 367, 0x730008, 0x95060a, hit ? .78 : .62, 0);
  for (double u : {0., 720.})
    gradient(u, 0, u == 0 ? 65 : 655, 0, 0x7e0006, 0x95060a, .76, 0);
  return finish(0, 0);
}

// Past the perimeter fence. No interactable props or enemies out here.
static void outskirts(int z, int n) {
  if (z == 1)
    return;
  if (z == 2 || z == 5 || z == 10) {
    for (int i = 0; i < 87; i++) {
      double x = r(252) - r(252), y = 194 + r(140) - r(140);
      ln(x, y, x + 4 + r(16), y, i % 3 ? 0x7992a1 : ink, 1, .34);
    }
    if (z == 5) {
      for (int j = 0; j < 24; j++) {
        double x = r(443) - 213, y = r(120) + 145;
        for (int k = 0; k < 7; k++)
          ln(x + r(24), y, x + r(27), y - 9 - r(23), 0x8d824e, 2, .74);
      }
      return;
    }
    for (int i = 0; i < 4; i++) {
      int x = (i - 2) * 93, y = 172 + i * 21 + r(22);
      rect(x - 5, y - 23, 10, 25, ink);
      rect(x - 4, y - 21, 3, 23, 0x574634);
      ell(x, y - 24, 5, 3, steel);
      for (int j = 0; j < 20; j++)
        rect(x - 4 + r(8), y + r(33), 4, 1, steel, .31);
    }
    if (n) {
      glow(15, 189, 28, z == 10 ? 0x78ffc9 : amber, .62);
      for (int j = 0; j < 42; j++)
        rect(7 + r(19), 192 + r(113), 2 + r(12), 1, amber, .45);
    }
    return;
  }
  cairo_save(ctx);
  cairo_translate(ctx, 0, 209);
  if (z != 0 && z != 12) {
    if (n)
      cairo_scale(ctx, -1, 1);
    cairo_translate(ctx, n ? 45 : -17, n ? 15 : -19);
  }
  if (z == 0) {
    cairo_save(ctx);
    cairo_translate(ctx, 0, -209);
    floorPlane();
    patch(4, 109, 0, 114, 352, .44);
    for (int j = 0; j < 352; j += 18)
      rect(118, j, 98, 9, ink, .78);
    for (double i : {137., 194.}) {
      rect(i, 0, 6, 352, ink);
      rect(i, 0, 3, 352, steel);
    }
    cairo_restore(ctx);
    if (n) {
      cairo_translate(ctx, 58, -63);
      railcar(2, 0, 0x392f2b);
    } else {
      mast(83, 17, 118, false);
      mast(-64, 6, 124, false);
      ln(-65, -118, 84, -101, ink, 9);
      for (int i = 0; i < 5; i++)
        ln(-64, -115 + i * 4, 84, -100 + i * 4, slate, 1.5);
    }
  } else if (z == 7 || z == 11) {
    for (int i = -1; i < 2; i++) {
      double u = i * 2.25;
      cube(u - 1., -1., 2., 2., 57, 0x283639, 0, z);
      double a = 32 * u, b = 19 * u;
      for (int j = 0; j < 6; j++)
        ln(a - 31 + j * 5, b - 56 + j * 3, a + 1 + j * 5, b - 75 + j * 3, ink, 4);
      if (n == 1 || i == 0) {
        ln(a - 14, b - 60, a + 5, b - 71, places[z].edge, 2);
        glow(a - 5, b - 61, 34, places[z].edge, .4);
      }
    }
  } else if (z == 3 || z == 9) {
    for (int j = n; j < 3; j++) {
      double a = (j - 1) * 118, b = j * 33;
      vessel(a, b, 44, 79 + 21 * j, z == 3 ? 0x512e24 : 0x34423f, z, n, false);
      if (n && j == 2) {
        ell(a, b - 121, 41, 19, ink);
        glow(a, b - 121, 54, z == 3 ? 0xff5310 : amber, .69);
      }
    }
  } else if (z == 4) {
    cube(-3, -1, 6, 2, 111, 0x564e44, 0, z);
    if (n)
      tree(-94, 83, 135, 2);
    for (int j = 0; j < 5; j++) {
      double x = -112 + j * 37, y = 19 * (x / 32 + 2);
      for (int k = 0; k < 3; k++) {
        rect(x, y - 99 + k * 31, 25, 22, ink);
        rect(x + 2, y - 97 + k * 31, 21, 18, r(5) ? slate : 0xba7835);
        rect(x + 11, y - 99 + k * 31, 2, 20, ink);
      }
    }
  } else if (z == 8) {
    for (int j = 0; j < (n ? 3 : 7); j++) {
      double x = r(316) - 161, y = r(117) - 60;
      crop(sheet(4), 3 * 443.5 + 5, 451, 435, 429, x - 59, y - 57, 119, 118);
    }
  } else if (z == 6)
    mast(n ? 20 : -64, 0, 157, n);
  else if (z == 12) {
    for (int i = -2; i <= 2; i++) {
      double x = i * 74, y = i * 27;
      for (int dir : {-1, 1}) {
        ln(x - 23, y + dir * 22, x + 23, y - dir * 22, ink, 11);
        ln(x - 23, y + dir * 22 - 2, x + 23, y - dir * 22 - 2, steel, 3);
      }
      ln(x, y, x + 33, y + 7, ink, 9);
    }
  }
  cairo_restore(ctx);
  path({0, 0, 352, 209, 0, 418, -352, 209}, 0x071424, 0, .32);
}
