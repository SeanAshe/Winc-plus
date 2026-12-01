//! 终端绘制的测试：粗体亮色的开关、样式段按格切分、折叠行数的分组、方块元素的形状、组字文字的位置、
//! 需要整形的文字所占的格子。

use super::*;

/// 对比度保护只调整文字：分隔符、制表符和方块元素保留程序指定的字色，与相邻格子的底色衔接。
#[test]
fn contrast_protection_leaves_shape_characters_alone() {
    let colors = Colors {
        p: &crate::theme::LIGHT,
        reverse: false,
        min: 3.0,
        bright: false,
    };
    // 前一段的底色作字色，后一段的底色作底色：两者接近，对比度不足。
    let (yellow, green) = ((0xd7, 0x99, 0x21), (0x68, 0x9d, 0x6a));
    let style = Style {
        fg: TermColor::Rgb(yellow.0, yellow.1, yellow.2),
        bg: TermColor::Rgb(green.0, green.1, green.2),
        ..Style::default()
    };
    let paint = colors.style(&style);
    assert_eq!(paint.shape, Color::hex(0xd79921));
    assert_eq!(paint.bg, Some(Color::hex(0x689d6a)));
    assert_ne!(paint.fg, paint.shape, "文字的颜色仍按对比度调整");

    // 淡色按底色调和后同样用于图形字符；隐藏的文字两种颜色都等于底色。
    let dim = Style {
        attrs: Attrs(Attrs::DIM),
        ..style
    };
    assert_eq!(colors.style(&dim).shape, colors.style(&dim).fg);
    let hidden = Style {
        attrs: Attrs(Attrs::HIDDEN),
        ..style
    };
    assert_eq!(colors.style(&hidden).shape, Color::hex(0x689d6a));

    for c in [
        '\u{e0b0}', '\u{e0b2}', '\u{e0b4}', '\u{e0d7}', '─', '█', '▟',
    ] {
        assert!(is_shape(c), "{c:?}");
    }
    // 图标（分支、锁）和普通文字仍受保护。
    for c in ['\u{e0a0}', '\u{e0a2}', '\u{f418}', 'a', '中', '■'] {
        assert!(!is_shape(c), "{c:?}");
    }
}
#[test]
fn a_light_theme_lifts_near_black_backgrounds() {
    let p = &crate::theme::LIGHT;
    let colors = Colors {
        p,
        reverse: false,
        min: 0.0,
        bright: false,
    };
    let input = Style {
        fg: TermColor::Rgb(0xff, 0xff, 0xff),
        bg: TermColor::Rgb(0x24, 0x24, 0x28),
        ..Style::default()
    };
    let bg = colors.style(&input).bg.unwrap();
    assert!(crate::theme::luminance(bg) > 0.7, "{bg:?}");
    let diff = Style {
        bg: TermColor::Rgb(0x2b, 0x3f, 0x2b),
        ..Style::default()
    };
    let bg = colors.style(&diff).bg.unwrap();
    assert!(bg.g >= bg.r && bg.g >= bg.b, "{bg:?}");
    assert!(crate::theme::luminance(bg) > 0.7, "{bg:?}");
    // 本来就亮的底色不动。
    let pale = Style {
        bg: TermColor::Rgb(0xe6, 0xf4, 0xea),
        ..Style::default()
    };
    assert_eq!(colors.style(&pale).bg, Some(Color::hex(0xe6f4ea)));
}

#[test]
fn a_light_theme_keeps_the_inverted_cursor_black() {
    let p = &crate::theme::LIGHT;
    let colors = Colors {
        p,
        reverse: false,
        min: 0.0,
        bright: false,
    };
    let cursor = Style {
        attrs: Attrs(Attrs::INVERSE),
        ..Style::default()
    };
    let paint = colors.style(&cursor);
    assert_eq!(paint.bg, Some(p.caret));
    assert!(crate::theme::luminance(paint.fg) > 0.7, "{:?}", paint.fg);
}

#[test]
fn a_dark_theme_keeps_near_black_backgrounds() {
    let p = &crate::theme::DARK;
    let colors = Colors {
        p,
        reverse: false,
        min: 0.0,
        bright: false,
    };
    let input = Style {
        bg: TermColor::Rgb(0x24, 0x24, 0x28),
        ..Style::default()
    };
    assert_eq!(colors.style(&input).bg, Some(Color::hex(0x242428)));
}
