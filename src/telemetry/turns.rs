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

pub(super) fn at_distance(track_id: i8, track_length_m: u16, distance_m: f32) -> Option<u8> {
    let &(_, reference_length, entries) = TRACKS.iter().find(|track| track.0 == track_id)?;
    let length = f32::from(track_length_m);
    let reference_length = f32::from(reference_length);
    if !distance_m.is_finite()
        || length == 0.0
        || (length - reference_length).abs() > reference_length * 0.05
        || !(-length..=length).contains(&distance_m)
    {
        return None;
    }
    let distance = distance_m.rem_euclid(length) / length * reference_length;
    let passed = entries.partition_point(|&entry| f32::from(entry) <= distance);
    Some(if passed == 0 { entries.len() } else { passed } as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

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
