// Faceplates are cached by finish, state and dimensions. Type and key legends
// are separate so a price or a callsign never creates another background.
static Texture faceplate(int variant, double w, double h) {
  int finishId = variant / 4;
  bool hot = variant % 4 == 1, down = variant % 4 == 2;
  bool primary = finishId == 0, danger = finishId == 2, selected = finishId == 4;
  bool locked = finishId == 5, row = finishId == 6, key = finishId == 7;
  bool menu = finishId == 8, installed = finishId == 9;
  U accent = danger ? 0xe67559 : installed ? 0x94bba5 : 0xf1b257;
  U top = primary ? 0xffce76 : locked ? 0x23292a : danger ? 0x542e27 : selected ? 0x544632 :
          installed ? 0x2e443b : menu || row ? 0x21292c : 0x374145;
  U bottom = primary ? 0xcf842c : danger ? 0x2c1816 : selected ? 0x291f15 :
             installed ? 0x14251f : locked ? 0x1c2223 : 0x10171a;
  if (hot) {
    top = blend(top, primary ? 0xfff3ba : accent, .43);
    bottom = blend(bottom, primary ? 0xffb048 : accent, .23);
  }
  if (down) {
    top = blend(bottom, 0x000000, .24);
    bottom = blend(top, accent, .33);
  }
  double cut = key ? 3 : row ? 4 : h >= 46 ? 10 : w <= 60 ? 4 : 6;
  begin(int(w * 2), int(h * 2));
  cairo_scale(ctx, 2, 2);
  // A pair of opposing clipped corners echoes the slant of the freight mark.
  auto outline = [&](double pad) {
    double k = cut + pad * .5;
    cairo_move_to(ctx, k, pad);
    cairo_line_to(ctx, w - pad, pad);
    cairo_line_to(ctx, w - pad, h - k);
    cairo_line_to(ctx, w - k, h - pad);
    cairo_line_to(ctx, pad, h - pad);
    cairo_line_to(ctx, pad, k);
    cairo_close_path(ctx);
  };
  outline(0);
  cairo_clip(ctx);
  rect(0, 0, w, h, 0x060909, .91);
  if (key) {
    rect(1, 1, w - 2, h - 3, 0x1d2021);
    rect(2, 1, w - 4, 1, 0xe9e2ca, .38);
    rect(2, h - 3, w - 5, 1, 0xe9e2ca, .19);
  } else {
    gradient(0, 0, 0, h, top, bottom, primary ? 1 : .92, .98);
    // Actual iron oxide and tool marks from the same material as the yard.
    if (!locked) {
      crop(sheet(6), 634 + r(116), 30 + r(370), min(480., w * 1.7), h * 1.7, 0, 0, w, h,
           primary ? .125 : selected ? .22 : .19);
      for (int j = 0; j < w * .24; ++j) {
        double x = r(int(w)), y = j % 2 ? r(5) : h - r(6);
        ln(x, y, x + 1 + r(9), y - r(3), j % 3 ? ink : ice, .6, .14);
      }
    }
    if ((primary || menu) && w > 160) {
      double plate = primary ? 57 : 47;
      path({0, 0, plate, 0, plate - 13, h, 0, h}, 0x070b0c, 0, primary ? .13 : .33);
      ln(plate, 0, plate - 13, h, primary ? 0xffeda6 : 0x819598, 1, .38);
      if (primary) {
        for (int i = 0; i < 6; ++i) {
          double x = w - 140 + i * 9.;
          path({x, h, x + 14, 0, x + 18, 0, x + 4, h}, 0x381810, 0, .035 + i * .013);
        }
      }
    }
    if (locked || (danger && w > 120)) {
      for (int i = 0; i < 5; ++i)
        ln(w - i * 5, h - 1, w + 11 - i * 5, h - 15, danger ? accent : ice, 2, danger ? .33 : .1);
    }
    U border = hot || primary || danger || selected || installed ? accent : 0xabb5b6;
    outline(.55);
    color(border, locked ? .13 : hot ? 1 : primary || selected ? .8 : row ? .12 : .39);
    cairo_set_line_width(ctx, 1.1);
    cairo_stroke(ctx);
    ln(cut, 1.5, w - 1, 1.5, down ? 0x050709 : 0xffebc1, 1, primary ? .72 : locked ? .05 : .16);
    ln(1, h - 2, w - cut, h - 2, 0x030606, 2, down ? .05 : .43);
    if (primary || hot) {
      outline(3);
      color(primary ? 0x442909 : accent, primary ? .36 : .5);
      cairo_set_line_width(ctx, 1);
      cairo_stroke(ctx);
    }
    if (selected || menu || danger || (hot && !primary)) {
      rect(1, cut, 2.5, h - cut - 1, border, menu && !hot ? .25 : .95);
      if (selected)
        rect(1, h - 3, w - cut - 1, 2, accent);
    }
  }
  auto a = finish();
  a.w = w;
  a.h = h;
  return a;
}
