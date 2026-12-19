use super::*;

pub(super) fn draw(c: &mut Canvas, s: f32, beat: f32) {
    let lift = -s * beat.cos();
    let twist = s * beat.sin();
    let x = 495. - 24. * lift + 11. * twist;
    let y = 546. - 99. * lift;
    let angle = -0.04 - 0.10 * lift + 0.08 * twist;
    let rim = accent(s);
    digit(c, s, x + 60., y - 292. + 6. * twist, lift);

    // The cuff follows the wrist, the elbow stays at the bottom of the frame.
    c.pose = Pose::new(0., 0., 0., s);
    let (u, v) = (x as i16, y as i16);
    c.poly(
        rim,
        &[
            271,
            837,
            292,
            739,
            u - 95,
            v + 90,
            u - 84,
            v + 55,
            u + 74,
            v + 64,
            u + 104,
            v + 142,
            538,
            847,
            477,
            909,
            317,
            918,
        ],
    );
    c.poly(
        0x634788,
        &[
            264,
            835,
            292,
            749,
            u - 91,
            v + 88,
            u + 67,
            v + 69,
            u + 96,
            v + 144,
            531,
            844,
            464,
            924,
            333,
            933,
        ],
    );
    c.poly(
        0x312954,
        &[
            265,
            839,
            283,
            774,
            u - 46,
            v + 118,
            u + 69,
            v + 145,
            506,
            778,
            519,
            840,
            469,
            919,
            286,
            921,
        ],
    );
    c.poly(
        INK,
        &[
            258,
            780,
            328,
            802,
            u - 68,
            v + 108,
            u + 41,
            v + 177,
            376,
            713,
            471,
            797,
            386,
            768,
            422,
            834,
            343,
            793,
            361,
            892,
            305,
            926,
        ],
    );
    c.poly(
        0x695286,
        &[
            u + 42,
            v + 128,
            u + 84,
            v + 125,
            508,
            807,
            477,
            849,
            487,
            766,
        ],
    );
    c.poly(
        rim,
        &[
            u - 75,
            v + 69,
            u + 74,
            v + 98,
            u + 79,
            v + 120,
            u + 25,
            v + 121,
            u - 79,
            v + 87,
        ],
    );
    c.line(0x9281af, (300., 862.), (345., 887.), 8.);

    c.pose = Pose::new(s * x, y, angle, s);
    // A palm seen from slightly above, with staggered, curled fingertips.
    c.poly(
        0xb04878,
        &[
            -57, 58, -72, 2, -51, -45, 32, -83, 103, -91, 164, -119, 187, -102, 178, -71, 115, -15,
            57, 18, 46, 72,
        ],
    );
    c.poly(
        0xffabab,
        &[
            -52, 47, -66, -2, -39, -45, 27, -83, 101, -79, 141, -46, 91, -9, 41, 12, 35, 66,
        ],
    );
    let curl = 10. * twist;
    for (i, (px, py)) in [(96., -118.), (144., -122.), (184., -98.), (202., -58.)]
        .into_iter()
        .enumerate()
    {
        let f = i as f32;
        let a = (26. + f * 7., -73. + f * 19.);
        let b = (px - 39., py + 37. + f * 3.);
        let tip = (px + curl, py + curl * 0.5);
        for (color, width) in [(0x752550, 35.), (if i == 3 { 0xffbdba } else { SKIN }, 23.)] {
            c.line(color, a, b, width);
            c.oval(color, b.0, b.1, width / 2., width / 2.);
            c.line(color, b, tip, width);
            c.oval(color, tip.0, tip.1, width / 2., width / 2.);
        }
        c.line(WHITE, (b.0, b.1 - 6.), (tip.0, tip.1 - 7.), 6.);
    }
    c.poly(
        SKIN,
        &[
            -50, -6, -31, -51, 15, -82, 65, -88, 82, -54, 65, -12, 32, 0, 22, 42, -29, 28,
        ],
    );
    c.poly(
        0xff9f9f,
        &[
            -38, -22, 22, -58, 56, -57, 11, -43, -4, -12, 31, -20, 7, 10, -39, 11,
        ],
    );
    c.poly(
        0xd96987,
        &[
            -64, -9, -81, -65, -73, -112, -60, -123, -46, -118, -44, -73, -6, -44, 4, -14,
        ],
    );
    c.poly(
        SKIN,
        &[
            -59, 4, -74, -63, -68, -109, -59, -116, -50, -108, -51, -69, -15, -42, -5, -7,
        ],
    );
    c.line(WHITE, (-65., -92.), (-65., -108.), 10.);
    c.poly(0x4a3869, &[-74, 5, 65, 36, 67, 119, -106, 86]);
    c.poly(INK, &[-68, 14, 59, 42, 55, 111, -96, 80]);
    c.line(rim, (-79., 45.), (61., 75.), 9.);
    for k in 0..6 {
        let left = -60. + 20. * k as f32;
        c.line(
            0x524467,
            (left, 38. + left * 0.2),
            (left - 9., 95. + left * 0.2),
            5.,
        );
    }
}

fn digit(c: &mut Canvas, s: f32, x: f32, y: f32, lift: f32) {
    let color = accent(s);
    let shadow = if s < 0. { 0x942559 } else { 0x234e97 };
    let pulse = (lift * 0.5 + 0.5).powi(3);
    let face = mix(color, WHITE, pulse * 0.59);
    let outline = if s < 0. {
        &[
            74, -104, 59, -66, -13, -66, -34, -44, -38, -18, 41, -18, 66, 8, 56, 74, 26, 104, -63,
            104, -87, 76, -63, -68, -23, -104,
        ][..]
    } else {
        &[
            -69, -104, 91, -104, 84, -59, 15, 35, -1, 104, -54, 104, -35, 19, 31, -62, -36, -62,
            -41, -33, -82, -33,
        ][..]
    };
    // Offset shadows and a brief chromatic split at the top of each beat.
    for (dx, dy, paint) in [(-10., 15., shadow), (0., 0., color), (4., -7., face)] {
        c.pose = Pose::new(s * x + dx, y + dy, 0., 1.);
        c.poly(paint, outline);
        if s < 0. {
            c.poly(
                0x1c0c2a,
                &[-40, 18, 14, 18, 21, 26, 15, 60, 7, 66, -43, 66, -49, 54],
            );
        }
    }
    c.line(WHITE, (-21., -107.), (59., -107.), 6.);
    c.star(WHITE, 70., -99., 12. + pulse * 17.);
    c.star(color, -105., 54., 8. + pulse * 10.);
    for i in 0..5 {
        let k = i as f32;
        let b = if i % 2 == 0 { 1. } else { -1. };
        let h = -75. + 39. * k;
        c.line(
            mix(shadow, color, pulse),
            (b * (74. + k * 3.), h),
            (b * (90. + k * 6. + pulse * 22.), h),
            4. + k,
        );
    }
    if lift > 0.94 {
        c.line(accent(-s), (-96., -44.), (-32., -44.), 7.);
        c.line(WHITE, (31., 81.), (103., 81.), 5.);
    }
    c.oval(mix(shadow, color, pulse), 0., 130., 46., 4.);
}
