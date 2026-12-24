// Each tile is eleven metres square. The letter still selects the loot
// table. W/H/D/V must have a clear centre. Solid props are also sight blockers.
// CHANNEL is open to fire, like the full-tile water in the original charts.
const LANDMARK: i32 = 15;
const CHANNEL: i32 = 16;
const RACK: i32 = 17;
fn district_cover(
    z: usize,
    t: u8,
    i: usize,
    j: usize,
    rng: &mut Rng,
    put: &mut impl FnMut(i32, i32, i32, i32, i32),
) -> Option<V> {
    let a = rng.roll(2) as i32;
    let odd = (i + j) % 2 == 1;
    let room = b"VDHW".contains(&t);
    let mut lamp = None;
    let mut group = |blocks: &[(i32, i32, i32, i32, i32)]| {
        for &(x, y, w, h, k) in blocks {
            put(x, y, w, h, k)
        }
    };
    match z {
        // Switchyard. An uninterrupted centre switching line and alternating
        // coupled pairs. The open crossover gives a short but exposed flank.
        0 => match t {
            b'T' => {
                group(&[(1, 1, 2, 6, 5), (7, 4, 2, 6, 5)]);
                if odd {
                    put(4, 1 + a * 5, 1, 3, LANDMARK)
                } else if a == 1 {
                    put(1, 8, 2, 3, RACK)
                }
            }
            b'C' => group(&[(1, 1, 2, 6, 4), (5, 1, 5, 2, 4), (6, 6 + a, 4, 2, 4)]),
            b'F' => group(&[
                (1, 2, 1, 1, 10),
                (3, 7, 1, 1, 10),
                (7, 1, 2, 2, 11),
                (7, 8, 2, 2, 7),
            ]),
            b'=' | b'.' => {
                if t == b'=' {
                    put(2 + a * 3, 7, 4, 2, 14)
                } else {
                    put(1, 1 + a * 7, 4, 1, 9)
                }
                lamp = Some(v(8.7, 1.2))
            }
            _ if room => {
                group(&[
                    (1, 1, 9, 1, 3),
                    (1, 2, 1, 6, 3),
                    (9, 5, 1, 5, 3),
                    (4, 8, 3, 1, 8),
                    (6, 3, 2, 1, 8),
                ]);
                lamp = Some(v(3., 3.))
            }
            _ => group(&[
                (2, 1 + a, 2, 2, 7),
                (7, 0, 1, 7, LANDMARK),
                (2, 7, 2, 2, 13),
            ]),
        },
        // Pine Hollow. Dense diagonal thickets, open clear cuts and long log piles.
        1 => {
            if room {
                group(&[
                    (2, 1, 6, 1, 3),
                    (2, 2, 1, 5, 3),
                    (6, 7, 4, 1, 3),
                    (9, 2, 1, 3, 3),
                    (1, 9, 5, 1, LANDMARK),
                    (6, 3, 1, 2, 8),
                ]);
                lamp = Some(v(4., 6.))
            } else if t == b'L' {
                group(&[
                    (1, 2, 6, 2, LANDMARK),
                    (4, 7, 6, 1, LANDMARK),
                    (8, 1, 2, 2, 11),
                    (1, 8, 1, 1, 10),
                ])
            } else {
                let flip = (i + 2 * j).is_multiple_of(3);
                for y in [1, 3, 6, 9] {
                    for x in [1, 3, 6, 9] {
                        let d: i32 = if flip { x - y } else { x + y - 10 };
                        if d.abs() <= 2 || rng.roll(5) == 0 {
                            continue;
                        }
                        put(x, y, 1, 1, 10)
                    }
                }
                if a == 1 {
                    put(4, 4, 2, 2, 11)
                }
            }
        }
        // Salt Quay. The pier heads are sheltered. The customs causeway has
        // two lanes and only a winch between them, with open water on each side.
        2 => {
            if room {
                group(&[
                    (1, 1, 8, 1, 3),
                    (1, 2, 1, 4, 3),
                    (3, 9, 7, 1, 3),
                    (9, 6, 1, 3, 3),
                    (7, 3, 2, 2, 7),
                ]);
                lamp = Some(v(2.7, 8.4))
            } else if t == b'=' {
                group(&[
                    (0, 0, 11, 2, CHANNEL),
                    (0, 9, 11, 2, CHANNEL),
                    (3 + a * 3, 4, 2, 2, LANDMARK),
                ]);
            } else {
                group(&[
                    (1, 1, 2, 7, 4),
                    (5, 3, 2, 7, 4),
                    (8, 1 + a * 6, 2, 2, LANDMARK),
                ]);
                lamp = Some(v(4., 1.))
            }
        }
        // Red Kilns. Fire across casting trenches, flank around the furnace.
        3 => {
            if t == b'K' || t == b'R' {
                group(&[(1 + a * 4, 2, 4, 4, LANDMARK), (1, 8, 8, 2, CHANNEL)]);
                put(8 - 7 * a, 1, 2, 2, 13)
            } else if t == b'=' {
                group(&[
                    (2, 0, 2, 7, CHANNEL),
                    (6, 4, 3, 3, LANDMARK),
                    (8, 9, 2, 2, 13),
                ])
            } else {
                group(&[
                    (0, 2, 4, 1, 3),
                    (3, 3, 1, 5, 3),
                    (6, 1, 3, 3, LANDMARK),
                    (7, 6, 1, 5, 3),
                    (1, 8, 2, 2, 13),
                ]);
                lamp = Some(v(5., 3.))
            }
        }
        // Crown Estate. Paired stairwells wrap inward around half-courts.
        4 => {
            if room {
                if i < 2 {
                    group(&[
                        (1, 1, 1, 9, 3),
                        (2, 1, 8, 1, 3),
                        (2, 9, 4, 1, 3),
                        (3, 3, 2, 2, LANDMARK),
                    ])
                } else {
                    group(&[
                        (9, 1, 1, 9, 3),
                        (1, 9, 8, 1, 3),
                        (5, 1, 4, 1, 3),
                        (6, 6, 2, 2, LANDMARK),
                    ])
                }
                put(3 + a * 3, if i < 2 { 7 } else { 3 }, 3, 1, 8);
                lamp = Some(v(5.4, 5.3))
            } else if t == b'A' {
                group(&[(1, 1, 2, 4, 14), (6, 2 + a * 3, 2, 4, 14), (2, 8, 2, 2, 11)])
            } else {
                if j == 2 && i == 2 {
                    put(3, 3, 4, 4, RACK)
                } else {
                    if j == 2 {
                        put(2 + a * 3, 1 + a * 6, 4, 2, 14)
                    } else {
                        put(1, 3, 2, 4, 14)
                    }
                    put(8, 4, 1, 1, 10)
                }
            }
        }
        // Floodplain. Timber footways between two lengths of submerged road.
        5 => {
            if t == b'=' {
                group(&[(0, 0, 11, 4, CHANNEL), (0, 7, 11, 4, CHANNEL)]);
                if odd {
                    put(3 + a * 4, 4, 1, 1, LANDMARK)
                }
            } else if room {
                group(&[
                    (2, 1, 6, 1, 3),
                    (7, 2, 1, 5, 3),
                    (1, 7, 3, 1, 3),
                    (2, 3, 2, 2, 7),
                    (8, 8, 2, 2, LANDMARK),
                ]);
                lamp = Some(v(5., 6.))
            } else {
                group(&[
                    (1, 1, 3 + a, 4, CHANNEL),
                    (6, 5, 4, 5, CHANNEL),
                    (2, 7, 2, 2, LANDMARK),
                    (7 + a, 1, 1, 1, 10),
                ]);
                if t == b'L' {
                    put(5, 2, 2, 2, 11)
                }
            }
        }
        // Relay Nine. Parallel bare cuts and isolated dish compounds.
        6 => {
            if room || t == b'R' {
                group(&[
                    (1, 1, 3, 3, LANDMARK),
                    (5, 1, 5, 1, 3),
                    (1, 6, 1, 4, 3),
                    (5, 9, 5, 1, 3),
                    (8, 5, 2, 2, 7),
                ]);
                lamp = Some(v(6., 3.))
            } else if t == b'=' || t == b'A' {
                group(&[(2, 1, 2, 2, 11), (7, 8, 2, 2, 11)])
            } else {
                group(&[
                    (1, 1, 2, 2, 11),
                    (3, 3, 2, 2, 11),
                    (8, 6, 2, 2, 11),
                    (7, 2, 1, 1, 10),
                    (1, 8, 1, 1, 10),
                ]);
                if t == b'L' || (odd && a == 1) {
                    put(3, 7, 3, 3, LANDMARK)
                }
            }
        }
        // South Arcade. Break sightlines perpendicular to the long retail aisles.
        7 => {
            if t == b'A' || t == b'=' {
                group(&[
                    (1, 2, 2, 2, LANDMARK),
                    (8, 7, 2, 2, LANDMARK),
                    (4, 8, 2, 1, 8),
                ])
            } else if t == b'V' || t == b'D' {
                group(&[
                    (0, 1, 6, 1, 3),
                    (7, 3, 3, 1, 3),
                    (1, 4, 2, 2, LANDMARK),
                    (3, 7, 4, 1, 8),
                    (9, 5, 1, 5, 8),
                ]);
                lamp = Some(v(3.4, 2.5))
            } else if odd {
                group(&[
                    (1, 1, 7, 1, 8),
                    (3, 3, 7, 1, 8),
                    (1, 7, 6, 1, 8),
                    (2, 9, 2, 1, 8),
                    (6, 9, 2, 1, 8),
                ]);
                if a == 1 {
                    put(8, 6, 2, 2, LANDMARK)
                }
            } else {
                group(&[
                    (1, 1, 1, 8, 8),
                    (3, 3, 1, 8, 8),
                    (7, 0, 1, 7, 8),
                    (9, 2, 1, 8, 8),
                ]);
                if t == b'H' {
                    put(4, 1, 3, 1, 3)
                } else if a == 1 {
                    put(4, 8, 2, 1, 8)
                }
                lamp = Some(v(5.4, 4.))
            }
        }
        // Pale Basin. Long, exposed switchbacks on terraced limestone benches.
        8 => {
            if room {
                group(&[
                    (1, 1, 5, 2, LANDMARK),
                    (8, 2, 1, 7, 3),
                    (1, 8, 4, 1, 3),
                    (2, 5, 2, 2, 13),
                ]);
                lamp = Some(v(6., 4.))
            } else if t == b'L' || t == b'F' {
                let y = if odd { 2 } else { 6 };
                group(&[
                    (0, y, 6, 2, LANDMARK),
                    (6, y + a, 3, 2, LANDMARK),
                    (3, 8 - y, 2, 2, 11),
                ]);
            } else if t == b'R' {
                group(&[(1, 1, 7, 2, RACK), (8, 5, 2, 2, 11), (1, 8, 4, 2, LANDMARK)]);
            } else if t == b'K' {
                group(&[(2, 1, 4, 4, 12), (6, 7, 4, 2, LANDMARK)])
            } else if t == b'A' {
                put(4, 3, 4, 2, 14)
            } else {
                put(4, 1 + a * 7, 2, 2, 11)
            }
        }
        // Tank Farm. Pipe bundles close one end of alternating service lanes.
        9 => {
            if t == b'K' {
                group(&[
                    (1, 1, 4, 4, 12),
                    (6, 1, 4, 4, 12),
                    (1 + a * 3, 7, 7, 1, LANDMARK),
                ])
            } else if room {
                group(&[
                    (2, 0, 1, 7, 3),
                    (4, 1, 6, 1, 3),
                    (7, 4, 1, 6, LANDMARK),
                    (1, 8, 4, 1, LANDMARK),
                ]);
                lamp = Some(v(5., 4.))
            } else {
                if odd {
                    group(&[(1, 1, 1, 8, LANDMARK), (8, 2, 1, 8, LANDMARK)]);
                } else {
                    group(&[
                        (1, 1, 7, 1, LANDMARK),
                        (4, 7, 6, 1, LANDMARK),
                        (1, 7, 2, 2, 13),
                    ]);
                }
                if t == b'R' {
                    put(4, 2 + a * 5, 2, 2, 13)
                }
            }
        }
        // Nine Locks. Offset lock gates create one narrow crossing per channel.
        10 => {
            if room {
                group(&[
                    (0, 1, 4, 1, 3),
                    (7, 1, 4, 1, 3),
                    (2, 4, 1, 6, 3),
                    (8, 5, 2, 2, LANDMARK),
                    (4, 8, 3, 1, 9),
                ]);
                lamp = Some(v(6., 3.))
            } else if t == b'=' || t == b'C' {
                let y = 2 + 4 * ((i + j) % 2) as i32;
                group(&[
                    (2, 0, 7, y, CHANNEL),
                    (2, y + 3, 7, 8 - y, CHANNEL),
                    (0, 1, 2, 2, LANDMARK),
                    (9, 8, 2, 2, LANDMARK),
                ]);
            } else {
                group(&[
                    (1, 2, 2, 2, LANDMARK),
                    (6, 4, 2, 6, LANDMARK),
                    (2, 8, 2, 2, 13),
                ])
            }
        }
        // White Vault. Linked clinical corridors with a two-cell airlock.
        11 => {
            group(&[
                (0, 0, 1, 4, 3),
                (0, 6, 1, 5, 3),
                (1, 0, 3, 1, 3),
                (6, 0, 5, 1, 3),
            ]);
            if t == b'R' || t == b'V' {
                group(&[(2, 3, 2, 5, RACK), (7, 3, 2, 5, RACK), (5, 9, 4, 1, 8)])
            } else if odd {
                group(&[(3, 3, 5, 1, 3), (3, 4, 1, 4, 3), (7, 6, 2, 3, 8)])
            } else {
                group(&[(7, 2, 1, 6, 3), (3, 8, 5, 1, 3), (2, 3, 2, 3, 8)])
            }
            if t == b'R' || t == b'V' || a == 1 {
                put(5, if odd { 7 } else { 2 }, 1, 1, LANDMARK)
            }
            lamp = Some(v(5., 5.))
        }
        // Breakpoint. A double dogleg through staggered reinforced emplacements.
        12 => {
            if room {
                group(&[
                    (0, 1, 7, 1, 9),
                    (7, 1, 3, 3, LANDMARK),
                    (2, 4, 1, 6, 9),
                    (6, 8, 4, 1, 9),
                ]);
                lamp = Some(v(4., 3.))
            } else if t == b'=' {
                group(&[(2, 0, 1, 7, 9), (7, 4, 1, 7, 9), (4, 1 + a * 7, 2, 2, 13)])
            } else if t == b'R' && odd {
                group(&[
                    (1, 1, 8, 1, 9),
                    (1, 3, 4, 2, 14),
                    (7, 4, 1, 6, 9),
                    (2, 8, 3, 1, 9),
                ])
            } else if t == b'K' || t == b'R' {
                group(&[
                    (1, 1, 4, 4, LANDMARK),
                    (6, 2, 5, 1, 9),
                    (1, 6, 2, 4, 9),
                    (6, 8, 4, 1, 9),
                ])
            } else {
                group(&[(2, 1, 1, 7, 9), (4, 7, 4, 2, 14), (7, 1, 1, 1, 10)])
            }
        }
        _ => unreachable!(),
    }
    lamp
}
