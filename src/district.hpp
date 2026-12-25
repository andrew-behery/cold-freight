// All terrain follows the projection in world.rs, including the unobstructed edges.
static void tree(double x, double y, double h, int variant) {
  crop(sheet(4), variant * 443.5 + 5, 4, 435, 436, x - h * .48, y - h, h * .96, h);
}
struct District {
  U ground, wall, edge;
  const char *sign;
};
static constexpr District places[] = {
    {0x87949c, 0x4b626c, 0xffb054, "DISPATCH"}, {0x82928c, 0x644c36, 0xf3b665, "RANGER"},
    {0x637782, 0x4f6872, 0xffb450, "CUSTOMS"},  {0x624e47, 0x824635, 0xff762a, "CAST  03"},
    {0x827f77, 0x978571, 0xffcb86, "BLOCK  C"}, {0x53645f, 0x5d6b5d, 0xe4b171, "PUMP"},
    {0x94a5b2, 0x465e7b, 0xf78461, "LINK  09"}, {0x726f68, 0x515455, 0x84e7d6, "MARKET"},
    {0xa99883, 0x786247, 0xfeb243, "CRUSHER"},  {0x6f7574, 0x647374, 0xffbe56, "PETROL"},
    {0x64797a, 0x4b7477, 0x9adcd2, "SLUICE"},   {0x889aa2, 0x90abb6, 0x82e8ff, "ISOLATION"},
    {0x75868f, 0x555e50, 0xffb167, "GARRISON"}};
static void stripe(double x, double y, double w, double h, U c) {
  rect(x, y, w, h, ink, .9);
  for (double j = x + 2; j < x + w - 12; j += 15)
    path({j, y, j + 7, y, j + 12, y + h, j + 5, y + h}, c, 0, .8);
}
static void ellipseClip(double x, double y, double w, double h) {
  cairo_save(ctx);
  cairo_translate(ctx, x, y);
  cairo_scale(ctx, w, h);
  cairo_arc(ctx, 0, 0, 1, 0, 6.29);
  cairo_restore(ctx);
  cairo_clip(ctx);
}
static void freightTracks() {
  for (int u : {88, 352}) {
    patch(4, u - 56, 0, 112, 484, .7);
    for (int j = 0; j < 484; j += 22) {
      int x = u - 46 + r(4);
      rect(x - 2, j, 95, 15, ink, .8);
      rect(x, j, 92, 11, 0x392f29);
      rect(x, j, 92, 1, ice, .36);
      rect(x + 6, j + 3, 75, 2, ink, .51);
      for (int a : {u - 32, u + 32}) {
        rect(a - 9, j, 18, 10, ink);
        rect(a - 9, j, 18, 2, steel);
        for (int b : {a - 8, a + 6})
          rect(b, j + 3, 3, 3, ice, .49);
      }
    }
    for (int x : {u - 32, u + 32}) {
      rect(x - 5, 0, 13, 484, ink, .75);
      rect(x - 4, 0, 9, 484, 0x695448);
      rect(x - 4, 0, 4, 484, 0xb4bbbc);
      rect(x - 4, 0, 1, 484, ice);
      for (int a : {37, 245, 445})
        rect(x - 5, a, 11, 3, ink);
    }
  }
}
static void outskirts(int z, int n);
static Texture groundArt(int kind, int n, int z) {
  begin(708, 424);
  cairo_translate(ctx, 354, 3);
  const auto &d = places[z];
  const bool snow = z == 0 || z == 1 || z == 6 || z == 12, sea = z == 2 || z == 10,
             inside = z == 7 || z == 11;
  U base = d.ground;
  cairo_save(ctx);
  cairo_matrix_t m = {32. / 44, 19. / 44, -32. / 44, 19. / 44, 0, 0};
  cairo_transform(ctx, &m);
  if (kind == 0)
    base = blend(ink, base, .38);
  if (kind == 0 && (sea || z == 5))
    base = z == 5 ? 0x1b2a20 : 0x101f2a;
  if (kind == 0 && inside)
    base = 0x10171c;
  if (kind == 1)
    base = z == 5 ? 0x334641 : 0x233b48;
  if (kind == 2)
    base = blend(base, ink, .42);
  // Extend the shaded edge beneath the filtered diamond to hide clear seams.
  rect(-1.25, -1.25, 486.5, 486.5, blend(base, 0x05070b, .53));
  rect(0, 0, 484, 484, base);
  cairo_rectangle(ctx, 0, 0, 484, 484);
  cairo_clip(ctx);
  const int mat = kind == 1   ? 6
                  : kind == 0 ? (sea || z == 5 ? 6
                                 : z == 8      ? 8
                                 : snow        ? 0
                                               : 1)
                  : kind == 2 ? 1
                  : z == 8    ? 8
                  : kind == 4 ? 5
                  : kind == 3 ? 0
                  : z == 3    ? 3
                              : 2;
  cairo_save(ctx);
  cairo_translate(ctx, 242, 242);
  if (kind != 1)
    cairo_rotate(ctx, n * 1.570796327);
  patch(mat, -246, -246, 492, 492, kind == 1 ? .68 : kind == 0 ? .22 : inside ? .24 : .50);
  if (snow && kind != 0)
    patch(0, -262, -281, 553, 544, kind == 4 ? .52 : .24);
  cairo_restore(ctx);
  // Ground details follow the district's routes. This is still clipped
  // to the local diamond, so the cost is paid once per texture variant.
  if (kind == 2 && z == 5) {
    for (int j = 0; j < 484; j += 17) {
      rect(j, 0, 16, 484, j % 3 ? 0x614632 : 0x765d43);
      rect(j, 0, 1, 484, ink);
      for (int v : {183, 298})
        ell(j + 8, v, 2, 2, ink);
    }
    patch(7, 0, 0, 484, 484, .44);
    for (int v : {178, 302}) {
      rect(0, v, 484, 5, ink, .67);
      for (int i = 0; i < 484; i += 29)
        rect(i, v, 12, 4, amber, .8);
    }
  } else if (z == 8 && kind > 0 && kind <= 5) {
    rect(0, 0, 484, 484, 0xa7906a, .75);
    patch(8, 0, 0, 484, 484, .8);
    if (kind == 2 || kind == 5) {
      for (int j : {101, 157, 317, 373}) {
        rect(0, j - 12, 484, 26, 0x654b31, .21);
        for (int k = 0; k < 484; k += 7)
          ln(k, j - 11, k + 4, j + 11, 0x4d3821, 3, .36);
      }
      for (int j = 0; j < 520; j++)
        ell(r(484), r(484), 1 + r(6), 1 + r(3), j % 3 ? ink : ice, .21);
    }
  } else if (kind == 1) {
    for (int i = 0; i < 6; i++) {
      int x = r(484), y = r(470);
      U c = i % 2 ? ink : amber;
      for (int j = 0; j < 46; j++) {
        int t = r(132);
        rect(x + t * .5 + r(38) - 19, y + t, 3 + r(35), 1 + r(3), c, .36 * (1. - t / 134.));
      }
    }
    for (int i = 0; i < 100; i++)
      rect(r(484), r(484), 2 + r(31), 1, ice, .25);
  } else if (kind == 3)
    freightTracks();
  else if (kind == 2) {
    for (int i = 0; i < 484; i += 69)
      rect(i, 239, 34, 4, 0xe8be70, .69);
    for (int j : {22, 461})
      rect(0, j, 484, 3, ice, .55);
    for (int j : {82, 163, 310, 391}) {
      rect(0, j, 484, 18, ink, .26);
      rect(0, j + 3, 484, 10, ink, .28);
      for (int x = 0; x < 484; x += 9)
        ln(x, j + 1, x + 4, j + 14, ink, 3, .32);
    }
  } else if (kind >= 5) {
    int spacing = inside ? 44 : 121;
    for (int j = 0; j < 484; j += spacing) {
      rect(0, j, 484, 1, ink, .53);
      rect(j, 0, 1, 484, ink, .53);
      rect(0, j + 1, 484, 1, ice, .22);
      rect(j + 1, 0, 1, 484, ice, .22);
    }
    if (z == 9 || z == 3) {
      for (int j = 0; j < 7; j++) {
        int x = r(440), y = r(435);
        ell(x, y, 24, 12, ink, .20);
        ell(x + 18, y + 8, 12, 6, ink, .25);
      }
    }
    if (z == 11) {
      rect(46, 0, 34, 484, 0x1a6678, .83);
      rect(0, 46, 484, 34, 0x1a6678, .83);
      for (int j = 110; j < 484; j += 44) {
        path({j * 1., 52, j + 9., 63, j * 1., 74}, ice, 3, .83);
        path({52, j * 1., 63, j + 9., 74, j * 1.}, ice, 3, .83);
      }
      mark(114, 113, 25, kind == 7 ? "AIRLOCK" : "STERILE", 0x374f55);
      if (kind == 8) {
        rect(362, 108, 50, 15, 0x94332a, .8);
        rect(379, 91, 15, 50, 0x94332a, .8);
      }
    } else if (z == 7) {
      for (int i = 0; i < 484; i += 44)
        for (int j = 0; j < 484; j += 44)
          if ((i + j) % 88 == 0)
            rect(i + 1, j + 1, 42, 42, 0x234849, .48);
      for (int j : {10, 467}) {
        rect(0, j, 484, 7, n == 1 ? 0x9f5935 : 0x466862, .95);
        rect(0, j + 2, 484, 1, ice);
      }
      mark(185, 259, 38, kind == 8 ? "MED" : "ARCADE", blend(base, ice, .29));
    } else if (z == 4 && kind >= 6) {
      for (int j = 0; j < 484; j += 21) {
        for (int i = 0; i < 484; i += 42) {
          rect(i + j % 2 * 20, j, 40, 19, (i + j) % 3 ? 0x6b493d : 0xb0765d, .29);
        }
      }
      for (int j = 0; j < 37; j++) {
        double x = r(460), y = r(88) + (j % 2 ? 350 : 0);
        for (int i = 0; i < 10; i++)
          ell(x + r(33), y + r(18), 4, 2, i % 3 ? 0x563824 : 0xd38138, .64);
      }
    } else if (z == 12 || z == 6) {
      patch(0, 0, 0, 484, 484, .78);
      for (int j = 0; j < 56; j++) {
        double x = r(462), y = r(462);
        ln(x, y, x + 17, y - 6, ice, 7, .4);
      }
      if (z == 6) {
        for (int k : {17, 29}) {
          cairo_arc(ctx, 108, 108, 66 + k, 0, 6.284);
          color(0xe97e55, .68);
          cairo_set_line_width(ctx, 5);
          cairo_stroke(ctx);
        }
      } else {
        for (int j : {69, 380}) {
          rect(0, j, 484, 36, ink, .24);
          for (int x = 0; x < 484; x += 14)
            path({(double)x, (double)j, x + 6., j + 17., (double)x, j + 35.}, ink, 6, .30);
        }
      }
    } else if (kind >= 6) {
      rect(43, 43, 398, 398, inside ? ice : ink, .15);
      for (int j : {39, 441}) {
        rect(39, j, 406, 5, d.edge, .57);
        rect(j, 39, 5, 406, d.edge, .57);
      }
      if (kind == 7)
        stripe(175, 411, 132, 11, d.edge);
      for (int i = 0; i < 30; i++) {
        int x = 90 + r(306), y = 78 + r(35);
        rect(x, y, 5 + r(9), 4 + r(7), i % 2 ? ice : ink, .52);
      }
    } else {
      for (int y : {9, 463}) {
        rect(0, y, 484, 3, 0xeab15c, .75);
        for (int x = 10; x < 474; x += 38)
          rect(x, y - 5, 4, 13, 0xeab15c, .5);
      }
      if (!inside && n != 0)
        mark(190, 269, 49, sea ? "PIER" : z == 8 ? "04" : n == 1 ? "B–2" : "C–6", blend(base, ice, .23));
    }
    if (sea) {
      for (int j : {0, 462}) {
        rect(j, 0, 22, 484, ink, .29);
        rect(j + 4, 0, 13, 484, 0x965f37, .44);
        for (int i = 0; i < 484; i += 16)
          rect(j, i, 7 + r(12), 3, ink, .38);
      }
    }
    if (z == 10 || z == 2 || z == 5) {
      for (int j = 0; j < 12; j++) {
        int x = r(444) + 20, y = (j % 2 ? 445 : 15) + r(19);
        ell(x, y, 18 + r(13), 4 + r(6), 0x223745, .26);
        ln(x - 11, y + 1, x + 8, y - 2, j % 3 ? ice : d.edge, 1.4, .47);
      }
      for (int j : {7, 466})
        for (int i = 0; i < 484; i += 36)
          rect(j, i, 8, 16, d.edge, .63);
    }
    if (z == 11 || z == 7) {
      for (int i = 0; i < 6; i++) {
        int x = r(418), y = r(427);
        rect(x, y, 9, 63, d.edge, .10);
        rect(x + 1, y + 3, 4, 58, ice, .17);
      }
    }
  }
  if (kind != 1) {
    for (int j = 0; j < (inside ? 8 : 26); j++) {
      int x = r(484), y = r(484);
      ell(x, y, 14 + r(38), 5 + r(21), ink, .08);
      if (!inside && j % 3 == 0) {
        for (int i = 0; i < 21; i++)
          ell(x + r(36) - 17, y + r(18) - 8, 6 + r(16), 1 + r(4), snow ? ice : ink, .10);
      }
    }
    if (kind >= 4 || kind == 3) {
      for (int j = 0; j < (kind == 4 ? 155 : 36); j++) {
        int x = r(484), y = r(484);
        for (int i = 0; i < 7; i++)
          rect(x + r(42) - 20, y + r(18) - 9, 1 + r(4), 1 + r(3), i % 2 ? ink : ice, .37);
      }
    }
  }
  if (!inside && kind > 0 && kind != 1) {
    for (int e = 0; e < 4; e++) {
      cairo_save(ctx);
      cairo_translate(ctx, 242, 242);
      cairo_rotate(ctx, 1.570796327 * e);
      cairo_translate(ctx, -242, -242);
      gradient(0, 0, 0, 43, base, base, kind == 3 ? .12 : .46, 0);
      for (int k = 0; k < 28; k++) {
        int x = r(484);
        ell(x, r(21), 6 + r(36), 3 + r(11), snow ? ice : ink, .08);
      }
      cairo_restore(ctx);
    }
  }
  if (z == 9 && kind >= 5) {
    for (int j : {31, 209, 263, 442}) {
      rect(0, j, 484, 9, ink, .72);
      for (int x = 0; x < 484; x += 8)
        rect(x, j, 3, 9, steel, .69);
    }
    for (int j = 0; j < 18; j++) {
      int x = r(484), y = r(484);
      ell(x, y, 32, 19, 0x102324, .41);
      ell(x + 9, y, 23, 14, 0x574614, .28);
      ln(x - 27, y - 3, x + 22, y - 6, 0x99a697, 1, .51);
    }
  }
  if (z == 10 && kind == 1)
    rect(0, 0, 484, 484, 0x165b51, .44);
  if (snow && kind > 0 && !inside)
    patch(0, -76 + 24 * n, -17, 632, 584, kind == 3 ? .24 : .17);
  yardFloor(z, kind, n);
  cairo_restore(ctx);
  if (kind == 4 || (kind == 0 && (z == 1 || z == 5 || z == 6 || z == 12))) {
    for (int i = 0; i < (kind ? 96 : 28); i++) {
      int x = 10 + r(332), y = 12 + r(330);
      double u = x - y, t = (x + y) * 19. / 32;
      for (int j = 0; j < 8; j++) {
        double l = u + r(10);
        ln(l, t, l - 8 + r(13), t - 3 - r(z == 5 ? 22 : 9), j % 3 ? 0x383b2f : 0xb19d65, 1, .72);
      }
    }
    if (!kind && z != 5) {
      for (int i = 0; i < 5; i++)
        tree(r(273) - 135, 158 + r(130), 81 + r(54), r(4));
      rect(-249, 0, 500, 0, ink);
    }
  }
  if (!kind)
    outskirts(z, n);
  return finish(354, 3);
}
// Draw a vertical face in local coordinates. Its front edge is always the collision edge.
static void face(int k, int z, int n, int side, double w, double h, U paint) {
  const auto &d = places[z];
  const bool longSide = w > 85;
  U c = blend(paint, ink, side ? .14 : .42);
  rect(0, 0, w, h, c);
  if (k == 3)
    patina(z == 11 ? 1 : 3, w, h, .86);
  if (k == 5 || k == 4) {
    // Rolled steel ribs, sliding doors, keeper bars and identity plates.
    for (int j = 3; j < w - 4; j += k == 5 ? 23 : 8) {
      rect(j, 1, 4, h - 2, ink, .47);
      rect(j - 1, 2, 1.5, h - 4, ice, .34);
      rect(j + 4, 2, 1, h - 4, red, .18);
    }
    if (!longSide) {
      for (double a : {8., w / 2 - 8, w / 2 + 8, w - 8}) {
        rect(a - 2, 3, 5, h - 6, ink, .68);
        rect(a - 1, 4, 2, h - 8, ice, .7);
        rect(a - 4, h * .62, 8, 4, ink);
        rect(a - 4, h * .62, 7, 1, ice);
      }
    } else {
      if (k == 5) {
        rect(66, 3, 61, h - 7, ink);
        rect(69, 5, 55, h - 11, blend(c, ice, .08));
        for (int x = 72; x < 122; x += 8)
          rect(x, 7, 3, h - 15, ink, .36);
        rect(66, 2, 63, 3, steel);
        rect(70, 28, 10, 5, ink);
        if (n % 2 == 0)
          rect(80, h - 14, 36, 4, ice, .68);
      }
      rect(9, 9, 45, 18, ink, .69);
      mark(12, 22, 12, n == 0 ? "NLR  18" : n == 1 ? "CF  234" : n == 2 ? "GK  77" : "C  410", ice);
      for (int j = 0; j < 3; j++)
        rect(10, 32 + j * 3, 11 + r(23), 1, ice, .7);
      rect(w - 33, 8, 18, 13, 0xdab868);
      rect(w - 31, 10, 14, 3, ink);
      for (int j = 0; j < 2; j++)
        rect(w - 31, 15 + j * 2, 12, 1, ink);
    }
    for (int a : {1, int(w) - 6}) {
      rect(a, 0, 5, h, ink, .52);
      rect(a, 0, 1, h, ice, .38);
    }
    patina(1, w, h, .49);
    if (w > 137) {
      // Slung iron chains on the long side of each wagon.
      for (int j = 0; j <= 29; ++j) {
        double f = j / 29., x = 4 + (w - 8) * f, y = 6 + sin(f * 3.14159) * (h - 14);
        ell(x, y, 4.1, 2.7, 0x100e0c);
        ell(x, y - 1, 3.2, 1.75, j % 2 ? 0x877a69 : 0x544838);
        ell(x, y, 2, .9, ink);
      }
    }
  } else if (k == 3) {
    for (int i = 1; i < w; i += 17) {
      rect(i, 0, 3, h, ink, .36);
      rect(i, 0, 1, h, ice, .34);
    }
    if (w >= 90) {
      for (int j = 10; j < w - 35; j += 49) {
        arch(j + 3, 7, r(3) == 0);
      }
      if (w > 180) {
        if (z != 7 && z != 11 && z != 4) {
          const char *alt[] = {"PLATFORM", "FIRE  6", "PIER  2", "BELT  8", "BLOCK  B", "DYKE",  "UPLINK",
                               "EXIT",     "PIT  04", "VALVE",   "LOCK  7", "INTAKE",   "ARMORY"};
          if (n < 3) {
            rect(22, 5, 102, 25, ink);
            mark(28, 24, 17, n == 1 ? alt[z] : d.sign, ice);
            rect(22, 5, 102, 2, d.edge);
          }
          if (n == 2) {
            for (int i = 0; i < 3; i++)
              rect(134, 15 + i * 9, 52, 7, steel);
          }
        }
        rect(w - 75, 11, 49, h - 11, 0x252e32);
        rect(w - 71, 13, 40, h - 15, slate);
        rect(w - 68, 16, 34, 11, ink);
        rect(w - 70, 40, 10, 3, ice);
      }
    }
    patina(1, w, h, .16);
    if (z == 11 && w >= 92) {
      rect(7, 5, 78, h - 6, 0x38464a);
      rect(11, 9, 70, h - 12, 0xb5c6c5);
      rect(12, 14, 68, 17, slate);
      rect(45, 9, 3, h - 9, ink);
      rect(12, 37, 68, 6, 0x437080);
      rect(8, 2, 76, 4, d.edge);
      mark(53, 26, 11, "04", ice);
      if (w > 175) {
        rect(112, 9, 124, 27, ink);
        const char *wards[] = {"+   WARD  04", "ISOLATION", "LAB    02", "INTAKE"};
        mark(118, 29, 20, wards[n], ice);
        rect(115, 36, 120, 3, red);
      }
    }
    if (z == 4 && w > 118) {
      rect(14, 3, 83, 22, 0x244458);
      mark(21, 20, 17, n == 0 ? "STAIR  3" : n == 1 ? "BLOCK  6" : n == 2 ? "CLINIC" : "LAUNDRY", ice);
    }
    if (z == 7 && w > 118) {
      for (int i = 0; i < 12; i++)
        rect(9, 14 + 3 * i, 116, 2, steel);
      rect(8, 1, 118, 18, 0x274f4b);
      const char *stores[] = {"+  PHARMACY", "BULLION", "TAPROOM", "MARKET"};
      mark(16, 16, 15, stores[n], ice);
    }
    if (z == 1 || z == 5) {
      for (int i = 0; i < h; i += 9)
        rect(0, i, w, 3, 0x3a2618, .62);
    }
    if (z == 12 || z == 8)
      stripe(0, h - 16, w, 10, amber);
    if (w >= 92) {
      rect(w - 49, 4, 35, 3, d.edge);
      glow(w - 32, 8, 31, d.edge, .47);
    }
  } else if (k == 7 || k == 8) {
    patch(k == 7 ? 7 : 3, 0, 0, w, h, .56);
    for (double j = 0; j < w; j += 32) {
      ln(j + 2, 2, j + 30, h - 3, ink, 5, .5);
      ln(j + 2, 1, j + 30, h - 4, paint, 2);
      rect(j, 0, 4, h, ink, .61);
      rect(j, 0, 1, h, ice, .46);
    }
    if (w > 42) {
      rect(10, 7, 19, 12, 0xd6cfad);
      rect(12, 9, 13, 3, ink);
      rect(12, 14, 9, 1, ink);
    }
  } else if (k == 9) {
    patch(2, 0, 0, w, h, .57);
    stripe(0, 4, w, 10, z == 11 ? d.edge : 0xc48b38);
    patina(1, w, h, .29);
    rect(8, h - 5, 12, 5, ink);
    rect(w - 18, h - 5, 11, 5, ink);
  }
  rect(0, 0, w, h, 0x07080a, side ? .08 : .23);
  rect(0, 0, w, 2, ice, .41);
  rect(0, h - 5, w, 5, ink, .65);
  rect(0, h - 6, w, 1, ice, .32);
  for (int j = 2; j < w - 2; j += 11)
    rect(j, h - 4, 2, 2, steel);
  for (int j = 0; j < w * .31; j++) {
    int x = r(int(w));
    rect(x, h - 3 - r(12), 1 + r(2), r(4), ink, .25);
    rect(x, 2, 1, r(15), 0x623d25, .4);
  }
}
static void cube(double x, double y, double w, double h, double l, U c, int k, int z, int n = 0) {
  cairo_save(ctx);
  cairo_translate(ctx, (x - y) * 32, (x + y) * 19);
  for (int side : {0, 1}) {
    cairo_save(ctx);
    cairo_translate(ctx, side ? -32 * h : 32 * (w - h), side ? 19 * h : 19 * (w + h));
    cairo_matrix_t m = {1., side ? 19. / 32 : -19. / 32, 0, 1, 0, -l};
    cairo_transform(ctx, &m);
    face(k, z, n, side, (side ? w : h) * 32, l, c);
    cairo_restore(ctx);
  }
  cairo_matrix_t m = {1, 19. / 32, -1, 19. / 32, 0, -l};
  cairo_transform(ctx, &m);
  double a = w * 32, b = h * 32;
  rect(0, 0, a, b, blend(c, ice, .31));
  patch(k == 7 ? 7 : k == 9 ? 2 : 3, 0, 0, a, b, .42);
  bool frost = z == 0 || z == 1 || z == 6 || z == 12;
  if (k == 3 || k == 4 || k == 5) {
    for (double j = 4; j < max(a, b) - 2; j += k == 5 ? 21 : 10) {
      if (a > b) {
        rect(j, 2, 3, b - 4, ink, .44);
        rect(j, 1, 1, b - 2, ice, .8);
      } else {
        rect(2, j, a - 4, 3, ink, .44);
        rect(1, j, a - 2, 1, ice, .8);
      }
    }
  }
  if (k == 7 || k == 8) {
    for (double j = 3; j < a; j += 11)
      rect(j, 0, 2, b, ink, .36);
    for (double j : {4., b - 8}) {
      rect(0, j, a, 5, ink, .67);
      rect(0, j, a, 1, ice, .5);
    }
    if (b >= 63 && a >= 63) {
      rect(9, 16, a - 18, b - 32, ink, .31);
      rect(11, 17, a - 22, b - 35, c, .8);
      for (double j = 14; j < a - 8; j += 13)
        rect(j, 18, 3, b - 37, ink, .54);
      rect(14, 24, 16, 9, ice, .65);
    }
  }
  if (frost && k != 0) {
    patch(0, 0, 0, a, b, k == 5 ? .63 : .41);
    for (int j = 0; j < (a + b) / 3; j++)
      rect(1 + r(a - 2), r(b - 1), 1 + r(4), 1, ice, .64);
  }
  if (k != 0)
    patina(k == 3 ? 0 : 1, a, b, k == 3 ? .66 : .46);
  rect(0, 0, 2, b, ice, .69);
  rect(0, b - 2, a, 2, ink, .53);
  rect(a - 2, 0, 2, b, ink, .4);
  if (k == 7 && a > 37 && b > 37) {
    for (double x : {9., a - 13}) {
      rect(x, 0, 5, b, ink, .76);
      rect(x, 0, 1, b, steel);
    }
    if (n == 1) {
      rect(16, 11, a - 32, b - 20, 0x666b47, .86);
      rect(17, 12, a - 34, 2, ice, .39);
    }
    if (n == 2) {
      rect(17, 6, 27, 31, 0xc3bb9f);
      mark(20, 22, 10, "D/7", ink);
      rect(20, 25, 18, 2, ink);
    }
  }
  if (k == 5) {
    for (int i : {29, 145}) {
      rect(11, i, 22, 15, slate);
      rect(12, i + 1, 19, 12, ice, .62);
    }
  }
  cairo_restore(ctx);
}
static void railcar(int n, int z, U c) {
  // Wheel trucks and couplings under a raised floor.
  for (double y : {22., 46., 143., 167.}) {
    double x = 63 - y, t = (63 + y) * 19 / 32.;
    ell(x, t - 7, 12, 12, 0x10171b);
    ell(x, t - 7, 8, 9, 0x43494c);
    ell(x, t - 7, 6, 7, ink);
    ell(x, t - 7, 3, 3, steel);
  }
  ln(-158, 121, -173, 131, ink, 8);
  rect(-179, 126, 14, 8, ink);
  rect(-179, 126, 13, 2, steel);
  ln(31, 12, 44, 4, ink, 8);
  cairo_save(ctx);
  cairo_translate(ctx, 0, -13);
  cube(0, 0, 2, 6, 10, ink, 0, z, n);
  cairo_translate(ctx, 0, -10);
  if (n == 2) {
    // Tank wagon, cylindrical shell projected along the track.
    // Work along the tank axis, including the rounded ends. This keeps the
    // weathering and the hoops inside the silhouette of the load.
    double y = 202 * 19. / 32 - 29;
    cairo_save(ctx);
    cairo_translate(ctx, -138, y);
    cairo_rotate(ctx, -atan2(19., 32.));
    cairo_arc(ctx, 174, 0, 33, -1.570796, 1.570796);
    cairo_arc(ctx, 0, 0, 33, 1.570796, 4.712389);
    cairo_close_path(ctx);
    cairo_clip(ctx);
    auto *g = cairo_pattern_create_linear(0, -33, 0, 33);
    stop(g, 0, 0x202523);
    stop(g, .09, 0x71827d);
    stop(g, .24, 0xaaa78d);
    stop(g, .51, 0x586559);
    stop(g, .83, 0x292f2b);
    stop(g, 1, 0x101110);
    cairo_set_source(ctx, g);
    cairo_paint(ctx);
    cairo_pattern_destroy(g);
    crop(sheet(6), 632, 45, 612, 363, -34, -34, 243, 68, .49);
    for (double u : {8., 44., 91., 138., 164.}) {
      for (int i = 0; i < 3; i++) {
        cairo_arc(ctx, u - i * 1.6, 0, 34, -1.57, 1.57);
        color(i == 1 ? 0x847868 : ink);
        cairo_set_line_width(ctx, 2.3);
        cairo_stroke(ctx);
      }
    }
    ln(20, -17, 173, -17, 0xe8c999, .85, .59);
    cairo_restore(ctx);
    ell(-138, y, 34, 33, 0x080b0b);
    cairo_save(ctx);
    ellipseClip(-138, y, 32, 31);
    gradient(-150, y - 32, -126, y + 32, blend(c, ice, .26), 0x121515);
    crop(sheet(6), 673, 143, 358, 358, -171, y - 32, 66, 66, .46);
    for (int i = 0; i < 28; ++i) {
      double a = i * 6.283 / 28;
      ell(-138 + 29 * cos(a), y + 28 * sin(a), 1, 1, 0xc6b999, .77);
    }
    cairo_restore(ctx);
    mark(-148, y + 5, 16, "82", ice);
    ell(-65, 15, 13, 8, ink);
    ell(-65, 12, 11, 6, 0x665b49);
    ell(-65, 11, 9, 5, 0x232221);
    ln(-72, 11, -59, 11, 0xbeae88, 1.4);
  } else if (n == 3) {
    cube(0, 0, 2, 6, 27, c, 5, z, n);
    for (int j = 0; j < 4; j++) {
      double x = 14 + j * 12;
      ln(x - 10, (x + 10) * .594 - 34, x - 180, (x + 180) * .594 - 34, 0x2b2320, 15);
      ln(x - 10, (x + 10) * .594 - 39, x - 180, (x + 180) * .594 - 39, 0x836249, 8);
      for (int j = 0; j < 33; j++) {
        int t = 11 + r(158);
        double u = (x + t) * .594 - 42 + r(8);
        ln(x - t, u, x - t - 8, u + 4, j % 2 ? ink : ice, 1.6, .65);
      }
      ln(x - 10, (x + 10) * .594 - 43, x - 180, (x + 180) * .594 - 43, ice, 2, .74);
      ell(x - 180, (x + 180) * .594 - 35, 5, 5, 0xbe9a71);
    }
    for (double y : {48., 140.})
      ln(12 - y, (y + 12) * .594 - 45, 59 - y, (y + 59) * .594 - 45, ink, 4);
  } else
    cube(0, 0, 2, 6, 58, c, 5, z, n);
  cairo_restore(ctx);
}

// Vertical vessels, rolled shell seams, a hatch and access ladder.
static void vessel(double X, double Y, double a, double l, U col, int z, int n, bool big) {
  cairo_save(ctx);
  cairo_translate(ctx, X, Y);
  double b = a * .515;
  auto tube = [&](double y, double width, U c) {
    cairo_save(ctx);
    cairo_scale(ctx, 1, .515);
    cairo_arc(ctx, 0, y / .515, a, 0, 3.142);
    color(c);
    cairo_set_line_width(ctx, width);
    cairo_stroke(ctx);
    cairo_restore(ctx);
  };
  ell(3, 3, a + 6, b + 5, ink, .52);
  ell(0, 0, a + 1, b + 2, ink);
  for (int i = -a; i < a; i++) {
    double x = i / a, y = b * sqrt(max(0., 1 - x * x));
    double shade = .2 + .4 * (x + 1) * .5;
    U wall = blend(col, ink, shade);
    if (x < -.1)
      wall = blend(wall, ice, .35 * max(0., 1. - abs(x + .55) * 2.3));
    rect(i, y - l, 1.2, l, wall);
    if (!r(8))
      rect(i, y - l, 1, r(int(l)), 0x6b392e, .39);
  }
  tube(-4, 6, ink);
  tube(-6, 2, steel);
  tube(-l + 6, 4, ink);
  tube(-l + 7, 1, ice);
  tube(-l * .44, 4, z == 3 ? 0xf18936 : z == 11 ? 0x90eaf4 : 0xaa6242);
  tube(-l * .44 + 3, 1, ink);
  ell(0, -l, a + 1, b + 1, ink);
  ell(0, -l - 2, a, b, blend(col, ice, .43));
  cairo_save(ctx);
  ellipseClip(0, -l - 2, a - 2, b - 1);
  patch(z == 0 || z == 12 ? 0 : 3, -a, -l - b, 2 * a, 2 * b, .47);
  for (int i = -a; i < a; i += big ? 18 : 11)
    rect(i, -l - b, 1, 2 * b, ink, .3);
  cairo_restore(ctx);
  double xx = -a * .4;
  ell(xx, -l + 1, a * .24, b * .24, ink);
  ell(xx, -l - 3, a * .22, b * .22, steel);
  ell(xx, -l - 4, a * .15, b * .15, slate);
  if (big) {
    rect(-44, -l + 51, 58, 22, ink, .7);
    mark(-40, -l + 68, 15, z == 3 ? "KILN" : z == 9 ? "OIL" : "TANK", ice);
    mark(-3, -l + 67, 11, to_string(n + 1).c_str(), amber);
    for (int j = 0; j < 10; j++)
      rect(32, -l + 32 + j * 9, 15, 3, 0x202628);
    for (int j : {31, 46}) {
      rect(j, -l + 25, 4, l + 12, ink);
      rect(j, -l + 25, 1, l + 12, ice);
    }
    for (int i = 0; i < 15; i++) {
      double t = i * .42;
      ln(cos(t) * a, sin(t) * b - l, cos(t) * a, sin(t) * b - l - 16, slate, 1.8);
      ln(cos(t) * a, sin(t) * b - l - 16, cos(t + .42) * a, sin(t + .42) * b - l - 16, 0xc99049, 2);
    }
    if (z == 3) {
      ell(0, -l, a * .58, b * .55, ink);
      ell(0, -l + 3, a * .52, b * .46, 0xff7722);
      ell(0, -l + 4, a * .35, b * .36, 0xffd276);
      glow(0, -l, 82, 0xf95a17, .63);
    }
  }
  cairo_restore(ctx);
}
// Extra hardware is kept on the surface of existing cover.
static void mast(double x, double y, double height, bool dish) {
  cairo_save(ctx);
  cairo_translate(ctx, x, y);
  for (int j : {-1, 1}) {
    ln(j * 15, 0, j * 5, -height, ink, 4);
    ln(j * 14, 0, j * 5, -height, steel, 1);
  }
  for (int j = 0; j < 6; j++) {
    double yy = -height * j / 6, d = 14 - j * 1.6;
    ln(-d, yy, d - 1, yy - height / 6, slate, 2);
    ln(d, yy, -d + 1, yy - height / 6, steel, 2);
  }
  if (dish) {
    ell(-10, -height * .71, 25, 22, ink);
    ell(-13, -height * .71 - 2, 24, 21, 0xaeb7b4);
    ell(-16, -height * .71 - 4, 18, 17, steel);
    ln(-13, -height * .71, -38, -height * .7, ink, 2);
  }
  rect(-4, -height - 7, 8, 6, red);
  glow(0, -height - 4, 26, 0xff492c, .64);
  cairo_restore(ctx);
}
static void overhead(int z, int n, double w, double h) {
  double x = (w - h) * 16, y = (w + h) * 9.5 - 32;
  cairo_save(ctx);
  cairo_translate(ctx, x, y);
  if (z == 0 && n == 0) {
    rect(-2, -55, 5, 58, ink);
    rect(-1, -51, 1, 51, steel);
    rect(-7, -74, 15, 29, ink);
    ell(0, -65, 4, 4, 0xff552b);
    ell(0, -53, 4, 4, 0x49332d);
    glow(0, -65, 28, red, .4);
    rect(-8, -75, 17, 3, ice);
  } else if (z == 6 && n % 2 == 0)
    mast(0, 0, 95 - n * 12, n == 0);
  else if (z == 12) {
    for (int i = -1; i <= 1; i++) {
      rect(i * 15 - 5, -12, 12, 18, 0x363f2b);
      ell(i * 15 + 1, -12, 6, 5, 0x84856c);
    }
    if (n % 2)
      mast(0, -5, 67, false);
  } else if ((z == 2 || z == 10) && n < 2) {
    for (int j = 0; j < 4; j++) {
      ell(-8, j * 3, 26, 11, 0x604331);
      ell(-8, j * 3, 23, 8, 0x998553);
      ell(-8, j * 3, 18, 6, slate);
    }
    rect(5, -13, 14, 19, ink);
    ell(12, -13, 12, 6, 0xa1733d);
    rect(-27, 5, 10, 11, ink);
    ell(-22, 5, 8, 4, 0x976d3e);
  } else if (z == 11 && n % 2 == 0) {
    rect(-19, -17, 38, 21, 0xd3d9da);
    rect(-3, -16, 6, 18, red);
    rect(-9, -10, 18, 6, red);
    ln(17, -3, 17, -59, ink, 2);
    ln(8, -59, 25, -59, steel, 2);
    rect(8, -57, 6, 12, ice);
    ln(11, -45, 13, -21, ice, 1);
    glow(16, -16, 33, 0x72cacc, .33);
  } else if (z == 11) {
    rect(-19, -33, 38, 34, 0x39434a);
    rect(-17, -31, 34, 25, 0x203e45);
    path({-15, -18, -8, -18, -5, -25, -2, -10, 1, -19, 7, -18, 14, -18}, 0x99ffde, 1.4);
    rect(-7, -3, 14, 5, steel);
    rect(-5, -38, 10, 4, ice);
  } else if (z == 7 && n == 1) {
    rect(-28, -37, 56, 36, 0x18292c);
    rect(-26, -35, 52, 3, 0x5fb3ac);
    mark(-22, -12, 16, "SALE", 0xd7c6a6);
  } else if (z == 7) {
    for (int i = -1; i <= 1; i++) {
      rect(i * 13 - 5, -15 + r(7), 11, 14, i < 0 ? 0x824f36 : 0x62786b);
      rect(i * 13 - 4, -8, 7, 3, ice);
    }
  } else if (z == 4) {
    for (int j = 0; j < 2; j++) {
      rect(-25 + j * 19, -9, 20, 15, j ? moss : 0x965749);
      rect(-24 + j * 19, -7, 17, 1, ice);
    }
  } else if (z == 3 || z == 9) {
    for (int i = 0; i < 3; i++) {
      int a = i * 10 - 17;
      rect(a, -35, 9, 39, ink);
      rect(a + 2, -34, 3, 37, steel);
      rect(a, -31, 9, 4, amber);
    }
  }
  cairo_restore(ctx);
}
static void vehicle(int z, int n, double w, double h) {
  bool flipped = w < h;
  cairo_save(ctx);
  if (flipped) {
    cairo_scale(ctx, -1, 1);
    swap(w, h);
  }
  const U paint[] = {0x764936, 0x395361, 0x484c46, 0x867060};
  U c = z == 4 ? 0xb88238 : z == 8 ? 0xc18e33 : z == 11 ? 0xccd4cf : z == 12 ? 0x525943 : paint[n];
  for (double q : {.2, .82}) {
    double x = (q * w - h) * 32, y = (q * w + h) * 19 - 5;
    ell(x, y, 13, 14, ink);
    ell(x, y, 8, 9, steel);
    ell(x, y, 6, 7, slate);
    ell(x, y, 2, 3, ink);
  }
  cairo_translate(ctx, 0, -11);
  cube(0, 0, w, h, 18, c, 0, z);
  cairo_translate(ctx, 0, -18);
  double height = (z == 4 || z == 11 || z == 12) ? 28 : 18;
  cube(.33, .15, w - 1.26, h - .30, height, ink, 0, z);
  double x = (w - 1.08 - h) * 32, y = (w - 1.08 + h) * 19;
  for (double i = .45; i < w - 1.19; i += .64) {
    double xx = (i - h + .15) * 32, yy = (i + h - .15) * 19;
    path({xx, yy - 3, xx, yy - height + 3, xx + 17, yy - height + 13, xx + 17, yy + 7}, 0x4f646b);
    ln(xx + 4, yy - 4, xx + 10, yy - height + 12, ice, 2, .34);
  }
  path({x + 10, y - 4, x + 10, y - height, x + 55, y - height - 27, x + 55, y - 31}, slate);
  ln(x + 21, y - 16, x + 42, y - height - 12, ice, 2, .48);
  for (int j : {6, 49}) {
    rect(64 + j, 10 + (49 - j) * .59, 9, 5, 0xe6d4b4);
  }
  cairo_translate(ctx, 0, -height);
  cube(.29, .1, w - 1.19, h - .2, 5, c, 0, z);
  if (z == 11) {
    rect(-9, 35, 19, 6, red);
    rect(-3, 28, 6, 20, red);
  }
  if (z == 12) {
    ell(0, 35, 19, 11, ink);
    ell(0, 31, 16, 9, moss);
    ln(0, 30, -33, 10, ink, 5);
  }
  if (z == 4) {
    rect(-24, 7, 44, 15, ink);
    mark(-18, 19, 12, n % 2 ? "08" : "DEPOT", amber);
  }
  if (z == 8) {
    stripe(-25, 24, 48, 9, amber);
    rect(-8, 9, 12, 8, slate);
  }
  if (z == 5 || z == 6) {
    rect(-30, 21, 45, 6, ink);
    rect(-21, 33, 43, 6, steel);
  }
  if (n == 1)
    for (int j = 0; j < 4; j++)
      ln(-28, 28 + j * 3, 25, 33 + j * 3, 0x22272a, 2);
  cairo_restore(ctx);
}

// Outfits for the same cover footprint in each of the closed districts.
static void wardBed(double w, double h, int n) {
  cairo_save(ctx);
  if (w > h) {
    cairo_scale(ctx, -1, 1);
    swap(w, h);
  }
  for (double x : {4., 28.})
    for (double y : {8., 32 * h - 8}) {
      double a = x - y, b = (x + y) * 19 / 32.;
      ell(a, b - 3, 4, 4, ink);
      ell(a, b - 3, 2, 2, steel);
      ln(a, b - 5, a, b - 20, slate, 3);
    }
  cairo_translate(ctx, 0, -15);
  cube(0, 0, w, h, 11, 0xa6bfbe, 0, 11);
  cairo_translate(ctx, 0, -12);
  cube(.06, .04, w - .12, h - .08, 6, 0x839a9b, 0, 11);
  cairo_translate(ctx, 0, -6);
  cube(.14, .10, w - .28, .43, 5, 0xd5d7cc, 0, 11);
  cube(.08, .75, w - .16, h - .95, 3, n ? 0x4f7779 : 0x607888, 0, 11);
  for (double y : {2., 32 * h - 4}) {
    for (double x : {1., 31.})
      ln(x - y, (x + y) * 19 / 32., x - y, (x + y) * 19 / 32. - 13, steel, 2.6);
    ln(1 - y, (1 + y) * 19 / 32. - 13, 31 - y, (31 + y) * 19 / 32. - 13, ice, 2.2);
  }
  double b = 31 - h * 32;
  if (n % 2) {
    ln(b, 19 * h, b, 19 * h - 48, ink, 2);
    ln(b - 8, 19 * h - 47, b + 7, 19 * h - 47, steel, 2);
    rect(b - 7, 19 * h - 46, 7, 15, ice, .94);
    ln(b - 3, 19 * h - 31, b + 1, 19 * h - 9, ice);
  }
  cairo_restore(ctx);
}
static void retail(double w, double h, int n) {
  cairo_save(ctx);
  U trim[] = {0x4f9590, 0xba7940, 0x8f4434, 0x346173};
  cube(0, 0, w, h, 30, trim[n], 0, 7);
  cairo_save(ctx);
  cairo_matrix_t top = {1, 19. / 32, -1, 19. / 32, 0, -30};
  cairo_transform(ctx, &top);
  rect(1, 1, w * 32 - 2, h * 32 - 2, trim[n], .74);
  for (int j = 0; j < w * h * 6; j++) {
    double u = r(int(w * 32 - 11)), v = r(int(h * 32 - 11));
    rect(u, v, 8, 9, ink, .62);
    rect(u, v, 7, 7, j % 3 ? 0xb9b898 : 0x995947);
  }
  cairo_restore(ctx);
  double a = -h * 32, b = h * 19;
  for (int j = 0; j < 3; j++) {
    ln(a, b - j * 9 - 7, a + w * 32, b + 19 * w - j * 9 - 7, ink, 3);
    ln(a + w * 32, b + 19 * w - j * 9 - 7, w * 32, w * 19 - j * 9 - 7, ink, 3);
    for (int k = 0; k < (w + h) * 2; k++) {
      double x = 4 + r(int(w * 32 - 8)), y = 4 + r(int(h * 32 - 8));
      U c = k % 2 ? 0x927860 : 0x8e9d8a;
      rect(a + x, b + x * .594 - j * 9 - 13, 4, 5, c);
      rect(w * 32 - y, w * 19 + y * .594 - j * 9 - 13, 5, 6, c);
    }
  }
  if (n % 2) {
    rect(-6, 0, 16, 14, ink);
    rect(-4, 2, 12, 9, 0x709691);
    rect(-7, 14, 23, 6, slate);
  }
  cairo_restore(ctx);
}
static void fortify(double w, double h) {
  cairo_save(ctx);
  cairo_matrix_t m = {1, 19. / 32, -1, 19. / 32, 0, 0};
  cairo_transform(ctx, &m);
  for (int j = 0; j < 3; j++) {
    for (double y = 8; y < h * 32; y += 14)
      for (double x = 11; x < w * 32; x += 23) {
        double xx = x - j * 7, yy = y - j * 7;
        ell(xx, yy, 13, 9, ink);
        ell(xx - 1, yy - .8, 12, 8, 0x7d775c);
        ell(xx - 2, yy - 2, 10, 6, 0x938b69);
        ln(xx - 6, yy, xx + 6, yy + 3, ink, 1, .34);
        if (!r(3))
          ell(xx, yy - 4, 9, 3, ice, .48);
      }
  }
  cairo_restore(ctx);
}
static Texture quay(int dir, int z) {
  begin(780, 530);
  cairo_translate(ctx, 390, 43);
  double x[] = {0, 352, 0, -352}, y[] = {0, 209, 418, 209};
  int next = (dir + 1) % 4;
  double vx = x[next] - x[dir], vy = y[next] - y[dir];
  for (int j = 0; j < 5; j++) {
    double a = x[dir] + vx * (j + .48) / 5., b = y[dir] + vy * (j + .48) / 5.;
    ell(a + 2, b + 6, 14, 7, ink, .52);
    rect(a - 6, b - 14, 12, 21, 0x4a3730);
    rect(a - 5, b - 11, 3, 15, 0xbb8154);
    ell(a, b - 13, 10, 6, ink);
    ell(a, b - 15, 9, 5, z == 2 ? 0xd79a4d : 0x779394);
    ln(a - 6, b - 16, a + 4, b - 17, ice, 1, .7);
    if (j == 2)
      for (int i = 0; i < 4; i++)
        ell(a + 14, b + i * 1.7, 11, 3, 0x967246, .74);
  }
  for (int i = 0; i < 144; i++) {
    double t = r(1000) * .001;
    double a = x[dir] + vx * t, b = y[dir] + vy * t;
    rect(a - 4, b + r(10) - 2, 7 + r(16), 1, i % 5 ? ice : amber, .26);
  }
  return finish(390, 43);
}
