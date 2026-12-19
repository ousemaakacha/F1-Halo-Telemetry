// Native controls and GDI decoration share this geometry so they reflow together.
use super::theme::Page;

pub type Bounds = (i32, i32, i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResponsiveLayout {
    pub width: i32,
    pub height: i32,
    pub content_height: i32,
    pub content_top: i32,
    pub viewport_left: i32,
    pub main_x: i32,
    pub main_width: i32,
    pub header_height: i32,
    pub page_top: i32,
    pub general_top: i32,
    pub general_height: i32,
    pub footer_top: i32,
    pub wide: bool,
    pub compact_nav: bool,
    pub single_column: bool,
    page: Page,
    scale_y: f32,
    body_shift: i32,
}

impl ResponsiveLayout {
    pub fn new(width: i32, height: i32, page: Page) -> Self {
        let width = width.max(320);
        let height = height.max(1);
        let wide = width >= 1180;
        let compact_nav = width < 850 || height < 700;
        let main_x = if compact_nav { 24 } else { 244 };
        // Reserve the viewport's native scrollbar, independently of the fixed chrome.
        let main_width = width - main_x - if wide { 334 } else { 42 };
        let single_column = main_width < 580;
        let header_height = if compact_nav && width < 600 { 144 } else { 86 };
        let content_top = header_height + if compact_nav { 60 } else { 0 };
        let viewport_left = if compact_nav { 0 } else { 216 };
        let page_top = content_top + 28;
        let body_shift = page_top - 114 + if single_column { 12 } else { 0 };
        let extra = if single_column {
            match page {
                Page::Layout => 348,
                Page::Radar | Page::Turns => 256,
                Page::Tyres => 328,
                Page::Colours => 438,
                Page::Connection => 86,
                Page::Diagnostics => 32,
                Page::Shortcuts => 0,
                Page::Recorder => 384,
                Page::Storage => 596,
            }
        } else {
            if page == Page::Storage { 344 } else { 0 }
        };
        let general_top = 688 + body_shift + extra;
        let general_height = if main_width >= 560 { 400 } else { 628 };
        let content_height = if wide {
            (712 + body_shift + extra).max(content_top + 632)
        } else {
            general_top + general_height + 24
        };
        // Keep controls at their readable size; shorter windows scroll instead of squeezing.
        let scale_y = 1.0;
        let footer_columns = if width - viewport_left >= 800 { 4 } else { 2 };
        let footer_count = if compact_nav { 5 } else { 4 };
        let footer_rows = (footer_count + footer_columns - 1) / footer_columns;
        let footer_top = height - (60 + footer_rows * 46);
        Self {
            width,
            height,
            content_height,
            content_top,
            viewport_left,
            main_x,
            main_width,
            header_height,
            page_top,
            general_top,
            general_height,
            footer_top,
            wide,
            compact_nav,
            single_column,
            page,
            scale_y,
            body_shift,
        }
    }

    fn y(&self, y: i32) -> i32 {
        if y < 86 { y } else { y + self.body_shift }
    }

    fn main(&self, (x, y, w, h): Bounds) -> Bounds {
        let map_x = |x| {
            if !self.single_column {
                self.main_x + (x - 244) * self.main_width / 620
            } else if x <= 264 {
                self.main_x + x - 244
            } else if x >= 844 {
                self.main_x + self.main_width + x - 864
            } else {
                self.main_x + 20 + (x - 264) * (self.main_width - 40) / 580
            }
        };
        (
            map_x(x),
            if self.wide {
                self.y(y)
            } else {
                y + self.body_shift
            },
            map_x(x + w) - map_x(x),
            if self.wide {
                (h as f32 * self.scale_y).round() as i32
            } else {
                h
            },
        )
    }

    fn card_column(&self, (x, y, w, h): Bounds, left: i32, dy: i32) -> Bounds {
        (
            self.main_x + (x - left) * self.main_width / 300,
            y + self.body_shift + dy,
            w * self.main_width / 300,
            h,
        )
    }

    pub fn map(&self, bounds: Bounds) -> Bounds {
        let (x, y, w, h) = bounds;
        if bounds == (24, 96, 272, 38) {
            return (24, self.header_height + 8, self.width - 48, 150);
        }
        if bounds == (0, 0, 216, 780) {
            return if self.compact_nav {
                (0, 0, self.width, self.header_height)
            } else {
                (0, 0, 216, self.height)
            };
        }
        if x == 0 && y == 85 {
            return (0, self.header_height - 1, self.width, h);
        }
        if x == 216 && w == 0 {
            return if self.compact_nav {
                (0, 0, 0, 0)
            } else {
                (216, 0, 0, self.height)
            };
        }
        if x == 892 && y == 86 {
            return if self.wide {
                (
                    self.width - 306,
                    self.content_top,
                    w,
                    self.content_height - self.content_top,
                )
            } else if w == 0 {
                (0, 0, 0, 0)
            } else {
                (
                    self.main_x,
                    self.general_top,
                    self.main_width,
                    self.general_height,
                )
            };
        }
        if y == 724 {
            if x < 216 && !self.compact_nav {
                return (22, self.height - 54, 172, 38);
            }
            let columns = if self.width - self.viewport_left >= 800 {
                4
            } else {
                2
            };
            let index = match x {
                244 => 0,
                434 => 1,
                608 => 2,
                916 => 3,
                _ => 4,
            };
            let left = self.viewport_left + 24;
            let inner = self.width - left - 24;
            let cell = (inner - (columns - 1) * 12) / columns;
            return (
                left + index % columns * (cell + 12),
                self.footer_top + 52 + index / columns * 46,
                if index == 4 { inner } else { cell },
                38,
            );
        }
        if x < 216 {
            if x == 16 && (148..148 + Page::ALL.len() as i32 * super::theme::NAV_STEP).contains(&y)
            {
                let index = (y - 148) / super::theme::NAV_STEP;
                return if self.compact_nav {
                    (0, 0, 0, 0)
                } else {
                    (16, 140 + index * 42, 184, 40)
                };
            }
            if self.compact_nav && y >= 86 {
                return (0, 0, 0, 0);
            }
            let ny = if y >= 615 {
                self.height - 142 + y - 638
            } else {
                self.y(y)
            };
            return (
                x,
                ny,
                w,
                if self.wide && y >= 86 {
                    (h as f32 * self.scale_y).round() as i32
                } else {
                    h
                },
            );
        }
        if y < 86 {
            if x >= 892 {
                return if !self.compact_nav {
                    (self.width - 264, y, 242, h)
                } else if self.header_height > 86 {
                    if self.width < 344 {
                        (24, 68, self.width - 48, 16)
                    } else {
                        (self.width - 205, 33, 181, h)
                    }
                } else {
                    (244, 60, self.width - 268, 18)
                };
            }
            return if self.header_height > 86 {
                (24, 86, self.width - 48, h)
            } else {
                (
                    self.main_x.max(244),
                    y,
                    self.width - self.main_x.max(244) - 24,
                    h,
                )
            };
        }
        if x >= 892 {
            return self.general(bounds);
        }
        if y == 700 {
            return (self.main_x, self.footer_top, self.main_width, h);
        }
        if y == 654 {
            return (
                self.viewport_left + 24,
                self.footer_top + 6,
                self.width - self.viewport_left - 48,
                40,
            );
        }
        if y < 196 {
            if x == 738 {
                return (
                    self.main_x + self.main_width - 126,
                    if self.wide {
                        self.y(111)
                    } else {
                        self.page_top - 3
                    },
                    126,
                    if self.wide {
                        (38.0 * self.scale_y).round() as i32
                    } else {
                        38
                    },
                );
            }
            return (
                self.main_x,
                if self.wide {
                    self.y(y)
                } else {
                    self.page_top + y - 114
                },
                self.main_width,
                if y == 153 && self.single_column {
                    42
                } else if self.wide {
                    (h as f32 * self.scale_y).round() as i32
                } else {
                    h
                },
            );
        }
        if self.page == Page::Storage {
            return self.storage(bounds);
        }
        if self.page == Page::Recorder && self.single_column {
            return self.recorder(bounds);
        }
        if !self.single_column {
            return self.main(bounds);
        }
        match self.page {
            Page::Radar | Page::Turns => {
                if y < 454 {
                    let right = x >= 564;
                    self.card_column(
                        bounds,
                        if right { 564 } else { 244 },
                        if right { 256 } else { 0 },
                    )
                } else {
                    let mapped = self.main(bounds);
                    (
                        mapped.0,
                        mapped.1 + 256,
                        mapped.2,
                        if y == 504 {
                            160
                        } else if y == 454 {
                            230
                        } else {
                            mapped.3
                        },
                    )
                }
            }
            Page::Layout => {
                if y < 454 {
                    let right = x >= 564;
                    return self.card_column(
                        bounds,
                        if right { 564 } else { 244 },
                        if right { 256 } else { 0 },
                    );
                }
                if y < 540 {
                    let top = 710 + self.body_shift;
                    return if x == 244 {
                        (self.main_x, top, self.main_width, 106)
                    } else if x == 264 {
                        (self.main_x + 20, top + 16, self.main_width - 40, h)
                    } else {
                        (self.main_x + 20, top + 50, self.main_width - 40, h)
                    };
                }
                let top = 836 + self.body_shift;
                let half = (self.main_width - 52) / 2;
                if x == 244 {
                    (self.main_x, top, self.main_width, 152)
                } else if y == 555 {
                    (self.main_x + 20, top + 15, self.main_width - 40, h)
                } else if x == 264 {
                    (self.main_x + 20, top + 45, self.main_width - 40, h)
                } else {
                    (
                        self.main_x + 20 + if x == 692 { half + 12 } else { 0 },
                        top + 99,
                        half,
                        h,
                    )
                }
            }
            Page::Tyres => {
                if y < 326 {
                    if x == 244 {
                        return (self.main_x, y + self.body_shift, self.main_width, 148);
                    }
                    if y == 258 {
                        return (
                            self.main_x + 20,
                            250 + self.body_shift,
                            self.main_width - 40,
                            h,
                        );
                    }
                    if x == 504 {
                        return (
                            self.main_x + 20,
                            278 + self.body_shift,
                            self.main_width - 40,
                            h,
                        );
                    }
                    return self.main(bounds);
                }
                if y < 580 {
                    let right = x >= 564;
                    return self.card_column(
                        bounds,
                        if right { 564 } else { 244 },
                        38 + if right { 256 } else { 0 },
                    );
                }
                (
                    self.main_x + 20,
                    self.body_shift + if x < 564 { 874 } else { 928 },
                    self.main_width - 40,
                    h,
                )
            }
            Page::Colours => {
                let row = (y - 196) / 146;
                let right = x >= 564;
                self.card_column(
                    bounds,
                    if right { 564 } else { 244 },
                    row * 146 + if right { 146 } else { 0 },
                )
            }
            Page::Connection => {
                if y < 370 {
                    if x == 244 {
                        return (self.main_x, y + self.body_shift, self.main_width, 240);
                    }
                    let right = x >= 640;
                    return (
                        self.main_x + 20,
                        y + self.body_shift + if right { 82 } else { 0 },
                        self.main_width - 40,
                        h,
                    );
                }
                if (425..=545).contains(&y) && x == 660 {
                    return (
                        self.main_x + self.main_width - 100,
                        y + self.body_shift + 86,
                        80,
                        h,
                    );
                }
                if (425..=545).contains(&y) && x == 264 && h != 0 {
                    return (
                        self.main_x + 20,
                        y + self.body_shift + 86,
                        self.main_width - 130,
                        h,
                    );
                }
                let mapped = self.main(bounds);
                (
                    mapped.0,
                    mapped.1 + 86,
                    mapped.2,
                    if y == 628 { 44 } else { mapped.3 },
                )
            }
            Page::Shortcuts => {
                if (x == 264 || x == 274) && (251..=477).contains(&y) {
                    let ny = if y < 382 {
                        if y < 280 { 246 } else { 300 }
                    } else if y < 470 {
                        432
                    } else {
                        486
                    };
                    return (
                        self.main_x + 20 + if x == 274 { 10 } else { 0 },
                        ny + self.body_shift,
                        self.main_width - if x == 274 { 60 } else { 40 },
                        if y == 251 || y == 437 { 42 } else { h },
                    );
                }
                self.main(bounds)
            }
            Page::Recorder | Page::Storage => self.main(bounds),
            Page::Diagnostics => {
                if x == 244 && y == 196 {
                    return (self.main_x, y + self.body_shift, self.main_width, 170);
                }
                if y == 252 {
                    return (
                        self.main_x + 20,
                        y + self.body_shift,
                        self.main_width - 40,
                        96,
                    );
                }
                let mapped = self.main(bounds);
                (
                    mapped.0,
                    mapped.1 + if y >= 354 { 32 } else { 0 },
                    mapped.2,
                    mapped.3,
                )
            }
        }
    }

    fn general(&self, (x, y, w, h): Bounds) -> Bounds {
        if self.wide {
            return (
                self.width - 306 + x - 892,
                self.y(y),
                w,
                (h as f32 * self.scale_y).round() as i32,
            );
        }
        let inner = self.main_width - 40;
        if self.general_height > 400 {
            return (
                self.main_x + 20 + (x - 916) * inner / 240,
                self.general_top + y - 86,
                w * inner / 240,
                h,
            );
        }
        if y < 180 {
            return (self.main_x + 20, self.general_top + y - 95, inner, h);
        }
        if y == 345 {
            return (0, 0, 0, 0);
        }
        if y == 576 {
            return (self.main_x + 20, self.general_top + 296, inner, h);
        }
        let col = (inner - 16) / 2;
        if y >= 590 {
            return if y < 613 {
                (self.main_x + 20, self.general_top + 314, inner, h)
            } else {
                (
                    self.main_x + 20 + if y >= 640 { col + 16 } else { 0 },
                    self.general_top + 347,
                    col,
                    h,
                )
            };
        }
        let behaviour = y >= 369;
        (
            self.main_x + 20 + if behaviour { col + 16 } else { 0 } + (x - 916) * col / 240,
            self.general_top + 84 + y - if behaviour { 369 } else { 180 },
            w * col / 240,
            h,
        )
    }

    fn storage(&self, bounds: Bounds) -> Bounds {
        let (x, y, _, h) = bounds;
        let mut mapped = self.main(bounds);
        let top = self.body_shift;
        if !self.single_column {
            match y {
                346 => mapped.3 = 618,
                484 => mapped.3 = 288,
                556 => {
                    mapped.1 = 784 + top;
                    mapped.3 = 110;
                }
                596 => mapped.1 = 910 + top,
                _ => (),
            }
            return mapped;
        }
        let left = self.main_x + 20;
        let inner = self.main_width - 40;
        match y {
            346 => (self.main_x, 346 + top, self.main_width, 914),
            374 => (left, top + if x == 264 { 374 } else { 444 }, inner, h),
            404 | 396 if x < 650 => (left, top + if x < 454 { 398 } else { 468 }, inner, h),
            396 => (left, 514 + top, inner, h),
            434 if x == 264 => (left, 564 + top, inner, h),
            434 => {
                let half = (inner - 12) / 2;
                (
                    left + if x == 650 { half + 12 } else { 0 },
                    610 + top,
                    half,
                    h,
                )
            }
            484 => (left, 662 + top, inner, 288),
            556 => (left, 962 + top, inner, 132),
            596 => (
                left,
                top + match x {
                    264 => 1106,
                    434 => 1156,
                    _ => 1206,
                },
                inner,
                h,
            ),
            _ => mapped,
        }
    }

    fn recorder(&self, bounds: Bounds) -> Bounds {
        let (x, y, _, h) = bounds;
        let left = self.main_x + 20;
        let inner = self.main_width - 40;
        let top = self.body_shift;
        if x == 244 {
            return if y == 196 {
                (self.main_x, y + top, self.main_width, 304)
            } else {
                (self.main_x, 520 + top, self.main_width, 500)
            };
        }
        let ny = match y {
            266 if x == 554 => 312,
            315 => 362,
            430 => 540,
            454 | 462 => 564,
            494 => {
                if x == 264 {
                    614
                } else {
                    688
                }
            }
            518 | 526 => {
                if x < 554 {
                    638
                } else {
                    712
                }
            }
            560 => match x {
                264 => 762,
                430 => 812,
                _ => 862,
            },
            604 => {
                if x == 264 {
                    912
                } else {
                    962
                }
            }
            _ => y,
        };
        (left, ny + top, inner, if y == 315 { 118 } else { h })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(page: Page) -> Vec<Bounds> {
        match page {
            Page::Radar | Page::Turns => vec![
                (244, 196, 300, 238),
                (564, 196, 300, 238),
                (244, 454, 620, 174),
            ],
            Page::Layout => vec![
                (244, 196, 300, 238),
                (564, 196, 300, 238),
                (244, 454, 620, 66),
                (244, 540, 620, 100),
            ],
            Page::Tyres => vec![
                (244, 196, 620, 110),
                (244, 326, 300, 236),
                (564, 326, 300, 236),
            ],
            Page::Colours => (0..6)
                .map(|i| (244 + i % 2 * 320, 196 + i / 2 * 146, 300, 126))
                .collect(),
            Page::Connection => vec![(244, 196, 620, 154), (244, 370, 620, 240)],
            Page::Shortcuts => vec![
                (244, 196, 620, 166),
                (244, 382, 620, 166),
                (244, 568, 620, 74),
            ],
            Page::Diagnostics => vec![(244, 196, 620, 138), (244, 354, 620, 286)],
            Page::Recorder => vec![(244, 196, 620, 220), (244, 420, 620, 230)],
            Page::Storage => vec![(244, 196, 620, 148), (244, 346, 620, 294)],
        }
    }

    #[test]
    fn sections_fit_landscape_portrait_and_small_windows_without_overlaps() {
        for (width, height) in [
            (1920, 1000),
            (1280, 660),
            (1180, 780),
            (1080, 1800),
            (900, 1400),
            (720, 1100),
            (540, 960),
            (360, 640),
            (320, 480),
        ] {
            for page in Page::ALL {
                let layout = ResponsiveLayout::new(width, height, page);
                let mapped: Vec<_> = cards(page).into_iter().map(|b| layout.map(b)).collect();
                for &(x, y, w, h) in &mapped {
                    assert!(
                        x >= 0
                            && y >= 0
                            && w > 0
                            && h > 0
                            && x + w <= width
                            && y + h <= layout.content_height,
                        "{page:?} at {width}x{height}: card {:?} escaped the content",
                        (x, y, w, h)
                    );
                    if !layout.wide {
                        assert!(y + h < layout.general_top);
                    }
                }
                for (i, &(x, y, w, h)) in mapped.iter().enumerate() {
                    for &(rx, ry, rw, rh) in &mapped[i + 1..] {
                        assert!(
                            x + w <= rx || rx + rw <= x || y + h <= ry || ry + rh <= y,
                            "{page:?} cards overlap at {width}x{height}"
                        );
                    }
                }
                assert!(layout.content_top < layout.footer_top);
                if !layout.wide {
                    assert!(layout.general_top + layout.general_height <= layout.content_height);
                }
                for x in [244, 434, 608, 916, 22] {
                    let (x, y, w, h) = layout.map((x, 724, 174, 38));
                    assert!(
                        x >= 0
                            && x + w <= width
                            && y >= layout.footer_top
                            && y + h <= layout.height,
                        "{page:?} footer at {width}x{height}: {:?}",
                        (x, y, w, h)
                    );
                }
            }
        }
    }

    #[test]
    fn portrait_moves_general_controls_below_settings_and_narrow_cards_stack() {
        let portrait = ResponsiveLayout::new(1080, 1800, Page::Layout);
        assert!(!portrait.wide);
        assert!(!portrait.compact_nav);
        assert!(portrait.map((916, 210, 114, 38)).1 > portrait.map((244, 540, 620, 100)).1 + 100);
        let narrow = ResponsiveLayout::new(540, 960, Page::Layout);
        assert!(narrow.compact_nav && narrow.single_column);
        let halo = narrow.map((244, 196, 300, 238));
        let tyres = narrow.map((564, 196, 300, 238));
        assert_eq!(halo.0, tyres.0);
        assert!(halo.1 + halo.3 < tyres.1);
        assert!(narrow.content_height > narrow.height);
    }
}
