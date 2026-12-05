//! Offline turn-entry references from MultiViewer circuit geometry; see docs/TURNS.md.

// shortcut: entries start up to 60 m before mapped apices; replace with game-calibrated entries if live testing needs finer timing.
const TRACKS: &[(i8, u16, &[u16])] = &[
    // Melbourne (2022).
    (
        0,
        5243,
        &[
            296, 397, 1020, 1174, 1373, 1801, 1917, 2115, 3224, 3341, 4040, 4303, 4548, 4712,
        ],
    ),
    // Shanghai (2019).
    (
        2,
        5440,
        &[
            514, 698, 851, 986, 1288, 1542, 2003, 2301, 2492, 2610, 3085, 3187, 3373, 4739, 4840,
            5116,
        ],
    ),
    // Sakhir (2022).
    (
        3,
        5327,
        &[
            645, 752, 855, 1434, 1698, 1805, 1897, 2140, 2500, 2608, 3367, 3762, 3980, 4783, 4884,
        ],
    ),
    // Catalunya (2023).
    (
        4,
        4597,
        &[
            752, 853, 1085, 1652, 2089, 2273, 2443, 2549, 2802, 3396, 3545, 3658, 3928, 4236,
        ],
    ),
    // Monte Carlo (2022).
    (
        5,
        3270,
        &[
            134, 524, 689, 815, 1041, 1161, 1260, 1342, 1657, 1985, 2071, 2265, 2417, 2492, 2581,
            2652, 2699, 2795, 2899,
        ],
    ),
    // Montreal (2022).
    (
        6,
        4325,
        &[
            165, 276, 644, 733, 925, 1147, 1251, 1916, 2017, 2594, 2707, 3068, 3786, 3862,
        ],
    ),
    // Silverstone (2022).
    (
        7,
        5835,
        &[
            392, 551, 807, 978, 1169, 1903, 2122, 2466, 2991, 3543, 3649, 3779, 3920, 4067, 4929,
            5380, 5485, 5620,
        ],
    ),
    // Hungaroring (2021).
    (
        9,
        4328,
        &[
            582, 1080, 1260, 1735, 1975, 2309, 2391, 2518, 2657, 2851, 3049, 3442, 3707, 3997,
        ],
    ),
    // Spa-Francorchamps (2021).
    (
        10,
        6962,
        &[
            322, 1001, 1118, 1224, 2346, 2445, 2590, 2982, 3224, 3740, 3987, 4408, 4566, 4862,
            5112, 5833, 6107, 6644, 6738,
        ],
    ),
    // Monza (2021).
    (
        11,
        5765,
        &[
            847, 935, 1418, 2065, 2151, 2476, 2796, 3866, 3971, 4068, 5146,
        ],
    ),
    // Singapore (2023).
    (
        12,
        4842,
        &[
            339, 433, 502, 628, 895, 1319, 1693, 1921, 2109, 2528, 2689, 2789, 2936, 3496, 3716,
            4204, 4301, 4543, 4661,
        ],
    ),
    // Suzuka (2025).
    (
        13,
        5757,
        &[
            642, 761, 1006, 1136, 1290, 1454, 1785, 2197, 2353, 2669, 2822, 3074, 3709, 3864, 4902,
            5295, 5391, 5533,
        ],
    ),
    // Yas Marina Circuit (2021).
    (
        14,
        5216,
        &[
            328, 569, 778, 970, 1361, 2558, 2647, 2818, 3633, 3970, 4129, 4259, 4373, 4489, 4755,
            4986,
        ],
    ),
    // Austin (2021).
    (
        15,
        5428,
        &[
            582, 825, 1088, 1191, 1283, 1405, 1633, 1787, 1894, 2090, 2472, 3662, 3895, 3991, 4170,
            4357, 4491, 4629, 4910, 5215,
        ],
    ),
    // Interlagos (2023).
    (
        16,
        4206,
        &[
            285, 394, 569, 1323, 1486, 1925, 2063, 2224, 2350, 2642, 2850, 3142, 3258, 3511, 3912,
        ],
    ),
    // Spielberg (2022).
    (
        17,
        4292,
        &[371, 1007, 1307, 2122, 2310, 2638, 2959, 3160, 3696, 3885],
    ),
    // Mexico City (2021).
    (
        19,
        4246,
        &[
            1146, 1242, 1309, 1975, 2070, 2181, 2515, 2632, 2726, 2890, 3001, 3549, 3728, 3820,
            3875, 3929, 4023,
        ],
    ),
    // Baku (2022).
    (
        20,
        5977,
        &[
            236, 576, 1440, 1664, 2001, 2090, 2446, 2644, 2717, 2745, 2784, 2836, 3207, 3435, 3658,
            4017, 4207, 4446, 4600, 4913,
        ],
    ),
    // Zandvoort (2021).
    (
        26,
        4222,
        &[
            301, 607, 772, 985, 1171, 1331, 1632, 1950, 2167, 2426, 3008, 3112, 3401, 3681,
        ],
    ),
    // Imola (2022).
    (
        27,
        4862,
        &[
            194, 824, 914, 1026, 1457, 1566, 1831, 2229, 2476, 2611, 2861, 2968, 3057, 3451, 3536,
            4050, 4245, 4385, 4694,
        ],
    ),
    // Jeddah (2022).
    (
        29,
        6112,
        &[
            425, 514, 624, 927, 1040, 1186, 1304, 1400, 1533, 1644, 1746, 1841, 2353, 2672, 2876,
            3005, 3115, 3329, 3527, 3735, 3936, 4179, 4283, 4411, 4702, 5064, 5450,
        ],
    ),
    // Miami (2022).
    (
        30,
        5357,
        &[
            319, 431, 529, 1082, 1220, 1369, 1507, 1617, 2133, 2413, 3053, 3169, 3295, 3393, 3440,
            3495, 4799, 4938, 5147,
        ],
    ),
    // Las Vegas (2023).
    (
        31,
        6123,
        &[
            218, 326, 501, 623, 1478, 1741, 1960, 2047, 2140, 2628, 2892, 3122, 3883, 5059, 5149,
            5208, 5930,
        ],
    ),
    // Losail (2023).
    (
        32,
        5378,
        &[
            737, 1028, 1251, 1670, 1827, 2139, 2535, 2727, 2848, 3080, 3391, 3698, 3899, 4104,
            4398, 4873,
        ],
    ),
];

// shortcut: spans follow smoothed map curvature, not in-game measurements; calibrate against UDP laps for precise entry/exit timing.
const CORNER_SPANS: &[(i8, &[(u16, u16)])] = &[
    // Melbourne.
    (
        0,
        &[
            (294, 396),
            (396, 584),
            (1020, 1146),
            (1146, 1300),
            (1333, 1522),
            (1814, 1916),
            (1916, 2073),
            (2073, 2322),
            (3224, 3341),
            (3370, 3464),
            (4062, 4150),
            (4298, 4472),
            (4562, 4689),
            (4689, 4860),
        ],
    ),
    // Shanghai.
    (
        2,
        &[
            (480, 666),
            (666, 834),
            (834, 978),
            (978, 1082),
            (1304, 1384),
            (1552, 1638),
            (1896, 2212),
            (2238, 2457),
            (2508, 2621),
            (2621, 2700),
            (3112, 3187),
            (3187, 3331),
            (3331, 3600),
            (4768, 4839),
            (4839, 4918),
            (5142, 5206),
        ],
    ),
    // Sakhir.
    (
        3,
        &[
            (658, 751),
            (751, 854),
            (854, 1008),
            (1414, 1588),
            (1626, 1805),
            (1805, 1897),
            (1897, 2072),
            (2144, 2270),
            (2454, 2607),
            (2607, 2710),
            (3302, 3590),
            (3644, 3902),
            (3931, 4150),
            (4770, 4883),
            (4883, 4986),
        ],
    ),
    // Catalunya.
    (
        4,
        &[
            (732, 852),
            (852, 976),
            (1019, 1429),
            (1592, 1884),
            (2000, 2169),
            (2240, 2427),
            (2427, 2548),
            (2548, 2632),
            (2746, 2956),
            (3370, 3530),
            (3530, 3658),
            (3658, 3850),
            (3914, 4108),
            (4166, 4398),
        ],
    ),
    // Monte Carlo.
    (
        5,
        &[
            (160, 242),
            (389, 666),
            (666, 811),
            (811, 946),
            (1062, 1146),
            (1182, 1259),
            (1259, 1342),
            (1342, 1426),
            (1551, 1776),
            (2010, 2070),
            (2070, 2136),
            (2276, 2401),
            (2401, 2492),
            (2492, 2575),
            (2608, 2651),
            (2651, 2699),
            (2699, 2795),
            (2822, 2898),
            (2898, 3016),
        ],
    ),
    // Montreal.
    (
        6,
        &[
            (172, 276),
            (276, 390),
            (644, 732),
            (732, 810),
            (920, 1097),
            (1148, 1251),
            (1251, 1400),
            (1926, 2016),
            (2016, 2114),
            (2602, 2707),
            (2707, 2838),
            (3080, 3220),
            (3796, 3862),
            (3862, 3972),
        ],
    ),
    // Silverstone.
    (
        7,
        &[
            (290, 531),
            (531, 740),
            (822, 952),
            (952, 1106),
            (1133, 1352),
            (1840, 2072),
            (2072, 2306),
            (2353, 2660),
            (2932, 3218),
            (3424, 3648),
            (3648, 3766),
            (3766, 3909),
            (3909, 4053),
            (4053, 4262),
            (4848, 5150),
            (5402, 5485),
            (5485, 5604),
            (5604, 5800),
        ],
    ),
    // Hungaroring.
    (
        9,
        &[
            (568, 704),
            (1038, 1230),
            (1230, 1432),
            (1732, 1903),
            (1903, 2203),
            (2310, 2390),
            (2390, 2470),
            (2508, 2647),
            (2647, 2807),
            (2807, 3009),
            (3009, 3184),
            (3442, 3562),
            (3660, 3860),
            (3911, 4184),
        ],
    ),
    // Spa-Francorchamps.
    (
        10,
        &[
            (328, 434),
            (988, 1117),
            (1117, 1223),
            (1223, 1336),
            (2338, 2445),
            (2445, 2567),
            (2567, 2722),
            (2946, 3174),
            (3174, 3364),
            (3710, 3923),
            (3923, 4188),
            (4388, 4547),
            (4547, 4758),
            (4854, 5010),
            (5046, 5408),
            (5738, 6038),
            (6038, 6264),
            (6662, 6737),
            (6737, 6820),
        ],
    ),
    // Monza.
    (
        11,
        &[
            (872, 935),
            (935, 1002),
            (1220, 1802),
            (2068, 2150),
            (2150, 2226),
            (2426, 2640),
            (2786, 2926),
            (3866, 3971),
            (3971, 4067),
            (4067, 4198),
            (5032, 5488),
        ],
    ),
    // Singapore.
    (
        12,
        &[
            (348, 432),
            (432, 502),
            (502, 612),
            (612, 726),
            (821, 1036),
            (1324, 1508),
            (1686, 1838),
            (1926, 2018),
            (2074, 2252),
            (2548, 2668),
            (2668, 2782),
            (2782, 2854),
            (2956, 3046),
            (3486, 3584),
            (3666, 3862),
            (4222, 4301),
            (4301, 4426),
            (4560, 4661),
            (4661, 4828),
        ],
    ),
    // Suzuka.
    (
        13,
        &[
            (612, 760),
            (760, 943),
            (978, 1130),
            (1130, 1280),
            (1280, 1431),
            (1431, 1630),
            (1679, 2052),
            (2228, 2306),
            (2356, 2486),
            (2680, 2815),
            (2815, 2948),
            (3038, 3376),
            (3706, 3846),
            (3846, 4072),
            (4874, 5122),
            (5282, 5391),
            (5391, 5510),
            (5510, 5708),
        ],
    ),
    // Yas Marina Circuit.
    (
        14,
        &[
            (324, 452),
            (562, 702),
            (733, 934),
            (1004, 1120),
            (1338, 1506),
            (2584, 2647),
            (2647, 2706),
            (2777, 2996),
            (3572, 3862),
            (3998, 4109),
            (4109, 4254),
            (4254, 4373),
            (4373, 4488),
            (4488, 4624),
            (4746, 4898),
            (4946, 5104),
        ],
    ),
    // Austin.
    (
        15,
        &[
            (580, 688),
            (763, 1017),
            (1044, 1186),
            (1186, 1283),
            (1283, 1389),
            (1389, 1579),
            (1620, 1778),
            (1778, 1893),
            (1893, 2033),
            (2033, 2232),
            (2474, 2590),
            (3670, 3800),
            (3856, 3991),
            (3991, 4088),
            (4128, 4286),
            (4323, 4483),
            (4483, 4619),
            (4619, 4830),
            (4860, 5050),
            (5200, 5338),
        ],
    ),
    // Interlagos.
    (
        16,
        &[
            (260, 394),
            (394, 480),
            (536, 788),
            (1296, 1464),
            (1464, 1688),
            (1910, 2053),
            (2053, 2215),
            (2215, 2346),
            (2346, 2520),
            (2624, 2766),
            (2806, 3048),
            (3128, 3257),
            (3257, 3442),
            (3442, 3762),
            (3762, 4124),
        ],
    ),
    // Spielberg.
    (
        17,
        &[
            (368, 522),
            (976, 1166),
            (1318, 1412),
            (2114, 2276),
            (2276, 2506),
            (2572, 2844),
            (2898, 3098),
            (3132, 3300),
            (3642, 3832),
            (3882, 4040),
        ],
    ),
    // Mexico City.
    (
        19,
        &[
            (1128, 1242),
            (1242, 1308),
            (1308, 1396),
            (1974, 2069),
            (2069, 2148),
            (2184, 2312),
            (2502, 2631),
            (2631, 2726),
            (2726, 2863),
            (2863, 3001),
            (3001, 3132),
            (3544, 3699),
            (3732, 3820),
            (3820, 3875),
            (3875, 3929),
            (3929, 4022),
            (4022, 4228),
        ],
    ),
    // Baku.
    (
        20,
        &[
            (236, 354),
            (594, 672),
            (1460, 1542),
            (1680, 1772),
            (2004, 2089),
            (2089, 2156),
            (2472, 2552),
            (2682, 2717),
            (2717, 2745),
            (2745, 2783),
            (2783, 2835),
            (2835, 2908),
            (3222, 3332),
            (3410, 3556),
            (3684, 3752),
            (4014, 4122),
            (4171, 4375),
            (4375, 4582),
            (4582, 4730),
            (4944, 5082),
        ],
    ),
    // Zandvoort.
    (
        26,
        &[
            (264, 458),
            (624, 743),
            (743, 908),
            (938, 1137),
            (1137, 1320),
            (1320, 1492),
            (1541, 1806),
            (1938, 2118),
            (2118, 2336),
            (2374, 2576),
            (3030, 3112),
            (3112, 3208),
            (3398, 3550),
            (3600, 3860),
        ],
    ),
    // Imola.
    (
        27,
        &[
            (174, 306),
            (860, 914),
            (914, 1004),
            (1032, 1146),
            (1460, 1565),
            (1565, 1654),
            (1830, 1980),
            (2228, 2374),
            (2448, 2576),
            (2603, 2764),
            (2864, 2968),
            (2968, 3056),
            (3056, 3128),
            (3480, 3535),
            (3535, 3606),
            (4058, 4184),
            (4246, 4375),
            (4375, 4490),
            (4692, 4862),
        ],
    ),
    // Jeddah.
    (
        29,
        &[
            (434, 514),
            (514, 586),
            (614, 744),
            (944, 1039),
            (1039, 1169),
            (1169, 1305),
            (1330, 1399),
            (1399, 1514),
            (1514, 1644),
            (1644, 1746),
            (1746, 1832),
            (1832, 1912),
            (2292, 2572),
            (2572, 2834),
            (2916, 3009),
            (3009, 3115),
            (3115, 3208),
            (3277, 3434),
            (3488, 3691),
            (3691, 3895),
            (3895, 4118),
            (4192, 4283),
            (4283, 4399),
            (4399, 4552),
            (4616, 4904),
            (4942, 5230),
            (5442, 5584),
        ],
    ),
    // Miami.
    (
        30,
        &[
            (328, 431),
            (431, 528),
            (528, 859),
            (1060, 1210),
            (1210, 1354),
            (1354, 1497),
            (1497, 1616),
            (1616, 1702),
            (2118, 2250),
            (2332, 2670),
            (3058, 3169),
            (3169, 3290),
            (3290, 3392),
            (3392, 3439),
            (3439, 3490),
            (3490, 3594),
            (4804, 4934),
            (4934, 5070),
            (5102, 5290),
        ],
    ),
    // Las Vegas.
    (
        31,
        &[
            (214, 325),
            (325, 462),
            (462, 622),
            (622, 726),
            (1472, 1592),
            (1696, 1910),
            (1910, 2046),
            (2046, 2130),
            (2130, 2246),
            (2488, 2810),
            (2850, 3067),
            (3136, 3252),
            (3794, 4032),
            (5068, 5148),
            (5148, 5208),
            (5208, 5288),
            (5922, 6123),
        ],
    ),
    // Losail.
    (
        32,
        &[
            (666, 894),
            (990, 1174),
            (1240, 1418),
            (1646, 1808),
            (1808, 1966),
            (2122, 2250),
            (2470, 2690),
            (2690, 2847),
            (2847, 3014),
            (3062, 3266),
            (3295, 3544),
            (3664, 3858),
            (3858, 4050),
            (4100, 4252),
            (4410, 4586),
            (4854, 5056),
        ],
    ),
];

fn reference_distance(reference_length: u16, track_length_m: u16, distance_m: f32) -> Option<f32> {
    let length = f32::from(track_length_m);
    let reference_length = f32::from(reference_length);
    if !distance_m.is_finite()
        || length == 0.0
        || (length - reference_length).abs() > reference_length * 0.05
        || !(-length..=length).contains(&distance_m)
    {
        return None;
    }
    Some(distance_m.rem_euclid(length) * (reference_length / length))
}

pub(super) fn at_distance(track_id: i8, track_length_m: u16, distance_m: f32) -> Option<u8> {
    let &(_, reference_length, entries) = TRACKS.iter().find(|track| track.0 == track_id)?;
    let distance = reference_distance(reference_length, track_length_m, distance_m)?;
    let passed = entries.partition_point(|&entry| f32::from(entry) <= distance);
    Some(if passed == 0 { entries.len() } else { passed } as u8)
}

const MAX_SHORT_STRAIGHT_M: f32 = 300.0;

pub(super) fn in_corner(
    track_id: i8,
    track_length_m: u16,
    distance_m: f32,
) -> Option<(u8, Option<&'static str>)> {
    let &(_, reference_length, _) = TRACKS.iter().find(|track| track.0 == track_id)?;
    let distance = reference_distance(reference_length, track_length_m, distance_m)?;
    let &(_, spans) = CORNER_SPANS.iter().find(|track| track.0 == track_id)?;
    let mut index = spans.partition_point(|&(_, end)| f32::from(end) <= distance);
    if spans
        .get(index)
        .is_none_or(|&(start, _)| distance < f32::from(start))
    {
        let previous = if index == 0 {
            spans.len() - 1
        } else {
            index - 1
        };
        let gap = (f32::from(spans[index % spans.len()].0) - f32::from(spans[previous].1))
            .rem_euclid(f32::from(reference_length));
        if gap * f32::from(track_length_m) / f32::from(reference_length) > MAX_SHORT_STRAIGHT_M {
            return None;
        }
        index = previous;
    }
    Some((index as u8 + 1, corner_name(track_id, index as u8 + 1)))
}

fn corner_name(track_id: i8, number: u8) -> Option<&'static str> {
    Some(match (track_id, number) {
        (0, 1) => "Jones",
        (0, 2) => "Brabham",
        (0, 3) => "Sports Centre",
        (0, 4) => "Hellas",
        (0, 5) => "Whiteford",
        (0, 9) => "Waite",
        (0, 10) => "Hill",
        (0, 11) => "Ascari",
        (0, 12) => "Stewart",
        (0, 13) => "Senna",
        (0, 14) => "Prost",
        (3, 1) => "Michael Schumacher",
        (4, 1 | 2) => "Elf",
        (4, 3) => "Renault",
        (4, 4) => "Repsol",
        (4, 5) => "Seat",
        (4, 7 | 8) => "Wurth",
        (4, 9) => "Campsa",
        (4, 10) => "La Caixa",
        (4, 12) => "Banc Sabadell",
        (4, 13) => "Europcar",
        (4, 14) => "New Holland",
        (5, 1) => "Sainte Devote",
        (5, 2) => "Beau Rivage",
        (5, 3) => "Massenet",
        (5, 4) => "Casino",
        (5, 5) => "Mirabeau Haute",
        (5, 6) => "Grand Hotel Hairpin",
        (5, 7) => "Mirabeau Bas",
        (5, 8) => "Portier",
        (5, 9) => "Tunnel",
        (5, 10 | 11) => "Nouvelle Chicane",
        (5, 12) => "Tabac",
        (5, 13..=16) => "Piscine",
        (5, 17 | 18) => "La Rascasse",
        (5, 19) => "Antony Noghes",
        (6, 1 | 2) => "Senna S",
        (6, 10) => "L'Epingle",
        (6, 13 | 14) => "Wall of Champions",
        (7, 1) => "Abbey",
        (7, 2) => "Farm",
        (7, 3) => "Village",
        (7, 4) => "The Loop",
        (7, 5) => "Aintree",
        (7, 6) => "Brooklands",
        (7, 7) => "Luffield",
        (7, 8) => "Woodcote",
        (7, 9) => "Copse",
        (7, 10 | 11) => "Maggotts",
        (7, 12 | 13) => "Becketts",
        (7, 14) => "Chapel",
        (7, 15) => "Stowe",
        (7, 16) => "Vale",
        (7, 17 | 18) => "Club",
        (9, 1) => "Piquet",
        (9, 2) => "Hamilton",
        (9, 3) => "Spring",
        (9, 4) => "Mansell",
        (9, 5) => "Mogyorod",
        (9, 6 | 7) => "Driving Center",
        (9, 8) => "Buda",
        (9, 9) => "Pest",
        (9, 10) => "Danube",
        (9, 11) => "Alesi",
        (9, 12) => "Schumacher",
        (9, 13) => "Senna",
        (9, 14) => "Szisz",
        (10, 1) => "La Source",
        (10, 2) => "Eau Rouge",
        (10, 3 | 4) => "Raidillon",
        (10, 5 | 6) => "Les Combes",
        (10, 7) => "Malmedy",
        (10, 8) => "Bruxelles",
        (10, 9) => "Jacky Ickx",
        (10, 10 | 11) => "Pouhon",
        (10, 12 | 13) => "Fagnes",
        (10, 14) => "Campus",
        (10, 15) => "Paul Frere",
        (10, 16 | 17) => "Blanchimont",
        (10, 18 | 19) => "Bus Stop",
        (11, 1 | 2) => "Variante del Rettifilo",
        (11, 3) => "Curva Biassono",
        (11, 4 | 5) => "Variante della Roggia",
        (11, 6) => "Lesmo 1",
        (11, 7) => "Lesmo 2",
        (11, 8..=10) => "Variante Ascari",
        (11, 11) => "Curva Alboreto",
        (12, 1) => "Sheares",
        (12, 7) => "Memorial",
        (13, 3..=6) => "S Curves",
        (13, 7) => "Dunlop",
        (13, 8 | 9) => "Degner",
        (13, 11) => "Hairpin",
        (13, 12) => "200R",
        (13, 13 | 14) => "Spoon",
        (13, 15) => "130R",
        (13, 16 | 17) => "Casio Triangle",
        (14, 9) => "Marsa",
        (15, 1) => "Big Red",
        (15, 20) => "The Andretti",
        (16, 1 | 2) => "Senna S",
        (16, 3) => "Curva do Sol",
        (16, 4 | 5) => "Descida do Lago",
        (16, 6 | 7) => "Ferradura",
        (16, 8) => "Laranjinha",
        (16, 9) => "Pinheirinho",
        (16, 10) => "Bico de Pato",
        (16, 11) => "Mergulho",
        (16, 12) => "Juncao",
        (16, 13) => "Cafe",
        (16, 14) => "Subida dos Boxes",
        (16, 15) => "Arquibancadas",
        (17, 1) => "Niki Lauda",
        (17, 4) => "Rauch",
        (17, 9) => "Jochen Rindt",
        (19, 17) => "Nigel Mansell",
        (26, 1) => "Tarzanbocht",
        (26, 2) => "Gerlachbocht",
        (26, 3) => "Hugenholtzbocht",
        (26, 4) => "Hunserug",
        (26, 5) => "Slotemakerbocht",
        (26, 6 | 7) => "Scheivlak",
        (26, 8) => "Mastersbocht",
        (26, 11 | 12) => "Hans Ernst Chicane",
        (26, 14) => "Arie Luyendykbocht",
        (27, 2..=4) => "Tamburello",
        (27, 5 | 6) => "Villeneuve",
        (27, 7) => "Tosa",
        (27, 9) => "Piratella",
        (27, 11 | 12) => "Acque Minerali",
        (27, 14 | 15) => "Variante Alta",
        (27, 17 | 18) => "Rivazza",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_spans_cover_all_tracks_and_hold_only_across_short_links() {
        assert_eq!(CORNER_SPANS.len(), TRACKS.len());
        for (&(id, length, entries), &(span_id, spans)) in TRACKS.iter().zip(CORNER_SPANS) {
            assert_eq!(span_id, id);
            assert_eq!(spans.len(), entries.len());
            for (index, &(start, end)) in spans.iter().enumerate() {
                assert!(start < end && end <= length);
                assert!(index == 0 || spans[index - 1].1 <= start);
                let expected = Some((index as u8 + 1, corner_name(id, index as u8 + 1)));
                assert_eq!(in_corner(id, length, f32::from(start) + 0.1), expected);
                assert_eq!(in_corner(id, length, f32::from(end) - 0.1), expected);
                let next_start = spans.get(index + 1).map_or(length, |span| span.0);
                if end < next_start {
                    let following = spans
                        .get(index + 1)
                        .map_or(length + spans[0].0, |span| span.0);
                    let link = (f32::from(following) - f32::from(end) <= MAX_SHORT_STRAIGHT_M)
                        .then_some((index as u8 + 1, corner_name(id, index as u8 + 1)));
                    assert_eq!(in_corner(id, length, f32::from(end)), link);
                    assert_eq!(
                        in_corner(id, length, (f32::from(end) + f32::from(next_start)) / 2.0),
                        link
                    );
                }
            }
            let last = spans.last().unwrap().1;
            let link = (f32::from(length - last + spans[0].0) <= MAX_SHORT_STRAIGHT_M)
                .then_some((spans.len() as u8, corner_name(id, spans.len() as u8)));
            assert_eq!(in_corner(id, length, 0.0), link);
            assert_eq!(in_corner(id, length, f32::from(spans[0].0) - 0.1), link);
        }
    }

    #[test]
    fn consecutive_corners_keep_the_current_name_until_the_next_entry() {
        for distance in [2640.0, 2640.1, 2700.0, 2785.9] {
            assert_eq!(in_corner(11, 5765, distance), Some((6, Some("Lesmo 1"))));
        }
        assert_eq!(in_corner(11, 5765, 2786.0), Some((7, Some("Lesmo 2"))));
        assert_eq!(in_corner(11, 5765, 2926.0), None);
        assert_eq!(in_corner(11, 5765, 3400.0), None);
        assert_eq!(
            in_corner(11, 5765, 3866.0),
            Some((8, Some("Variante Ascari")))
        );
        assert_eq!(in_corner(27, 4862, -1.0), Some((19, None)));
        assert_eq!(in_corner(27, 4862, 0.0), Some((19, None)));
        assert_eq!(in_corner(27, 4862, 173.9), Some((19, None)));
        assert_eq!(in_corner(27, 4862, 174.0), Some((1, None)));
    }

    #[test]
    fn short_link_limit_uses_metres_reported_by_the_game() {
        assert_eq!(in_corner(9, 4328, 1600.0), Some((3, Some("Spring"))));
        assert_eq!(in_corner(9, 4329, 1600.0 * 4329.0 / 4328.0), None);
        assert_eq!(
            in_corner(9, 4200, 1600.0 * 4200.0 / 4328.0),
            Some((3, Some("Spring")))
        );
    }

    #[test]
    fn corner_names_follow_numbering_and_unnamed_corners_have_no_second_line() {
        assert_eq!(in_corner(7, 5891, 2500.0), Some((8, Some("Woodcote"))));
        assert_eq!(
            in_corner(11, 5793, 900.0),
            Some((1, Some("Variante del Rettifilo")))
        );
        assert_eq!(
            in_corner(11, 5793, 1100.0),
            Some((2, Some("Variante del Rettifilo")))
        );
        assert_eq!(in_corner(11, 5793, 4500.0), None);
        assert_eq!(in_corner(11, 5793, 0.0), None);
        assert_eq!(
            in_corner(11, 5793, -493.0),
            Some((11, Some("Curva Alboreto")))
        );
        assert_eq!(in_corner(29, 6112, 450.0), Some((1, None)));
        for id in [-1, 39, 40, 41, 42, 127] {
            assert_eq!(in_corner(id, 5793, 900.0), None);
        }
        for distance in [f32::NAN, f32::INFINITY, -5794.0, 5794.0] {
            assert_eq!(in_corner(11, 5793, distance), None);
        }
        assert_eq!(in_corner(11, 100, 50.0), None);
    }

    #[test]
    fn monza_advances_at_turns_and_holds_on_straights_and_over_the_line() {
        assert_eq!(at_distance(11, 5793, 900.0), Some(1));
        assert_eq!(at_distance(11, 5793, 1000.0), Some(2));
        assert_eq!(at_distance(11, 5793, 1300.0), Some(2));
        assert_eq!(at_distance(11, 5793, 1600.0), Some(3));
        assert_eq!(at_distance(11, 5793, 5700.0), Some(11));
        assert_eq!(at_distance(11, 5793, 0.0), Some(11));
        assert_eq!(at_distance(11, 5793, 5793.0), Some(11));
        assert_eq!(at_distance(11, 5793, -93.0), Some(11));
    }

    #[test]
    fn maps_are_ordered_and_keep_real_corner_numbers() {
        assert_eq!(TRACKS.len(), 24);
        for (index, &(id, length, entries)) in TRACKS.iter().enumerate() {
            assert!(index == 0 || TRACKS[index - 1].0 < id);
            assert!(!entries.is_empty() && entries.len() <= 27);
            assert!(entries[0] > 0 && entries[entries.len() - 1] < length);
            assert!(entries.windows(2).all(|pair| pair[0] < pair[1]));
            for (index, &entry) in entries.iter().enumerate() {
                assert_eq!(
                    at_distance(id, length, f32::from(entry) + 0.1),
                    Some(index as u8 + 1)
                );
            }
        }
        assert_eq!(
            TRACKS.iter().find(|track| track.0 == 9).unwrap().2.len(),
            14
        );
    }

    #[test]
    fn unknown_layouts_and_invalid_distances_have_no_turn() {
        for id in [-1, 1, 39, 40, 41, 42, 127] {
            assert_eq!(at_distance(id, 5793, 700.0), None);
        }
        for distance in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5794.0, 5794.0] {
            assert_eq!(at_distance(11, 5793, distance), None);
        }
        for length in [0, 100, 20_000] {
            assert_eq!(at_distance(11, length, 700.0), None);
        }
    }
}
