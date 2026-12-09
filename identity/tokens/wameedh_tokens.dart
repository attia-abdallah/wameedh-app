// Wameedh tokens, generated from tokens.json. Do not edit by hand.
import 'package:flutter/material.dart';

@immutable
class WameedhColors extends ThemeExtension<WameedhColors> {
  const WameedhColors({
    required this.page,
    required this.surface,
    required this.raised,
    required this.ink,
    required this.copy,
    required this.muted,
    required this.accent,
    required this.onAccent,
    required this.accentTint,
    required this.copper,
    required this.copperDeep,
    required this.copperMetal,
    required this.copperLit,
    required this.stroke,
    required this.hairline,
    required this.glass,
    required this.success,
    required this.successTint,
    required this.error,
    required this.errorTint,
  });

  final Color page;
  final Color surface;
  final Color raised;
  final Color ink;
  final Color copy;
  final Color muted;
  final Color accent;
  final Color onAccent;
  final Color accentTint;
  final Color copper;
  final Color copperDeep;
  final Color copperMetal;
  final Color copperLit;
  final Color stroke;
  final Color hairline;
  final Color glass;
  final Color success;
  final Color successTint;
  final Color error;
  final Color errorTint;

  static const night = WameedhColors(
    page: Color(0xFF080C12), // Background
    surface: Color(0xFF121A26), // Cards, sheets, panels
    raised: Color(0xFF1A2434), // Active rows, inputs
    ink: Color(0xFFE5ECF5), // Headings, key text, the mark
    copy: Color(0xFFA7B5C7), // Body text
    muted: Color(0xFF7F8DA0), // Captions and meta
    accent: Color(0xFFB7D4FA), // Light: one action or one key fact
    onAccent: Color(0xFF0B1422), // Text on accent
    accentTint: Color(0xFF192A3F), // Solid accent background
    copper: Color(0xFFBF8C6E), // Thin trace lines only, flat, never status or decoration
    copperDeep: Color(0xFF94604A), // Brushed copper texture, darkest streak
    copperMetal: Color(0xFFB07A5C), // Brushed copper texture, base (only inside a trace 32 px or wider)
    copperLit: Color(0xFFC99880), // Brushed copper texture, lightest streak
    stroke: Color(0x36E5ECF5), // Input and divider lines
    hairline: Color(0x17E5ECF5), // Quiet edges
    glass: Color(0xB8121A26), // Floating controls only, max 2 blurs on screen
    success: Color(0xFF8BD19A), // Real exception only, with icon and word
    successTint: Color(0xFF172C1C), // Solid tint behind success
    error: Color(0xFFE99390), // Real exception only, with icon and word
    errorTint: Color(0xFF381E1D), // Solid tint behind error
  );

  static const day = WameedhColors(
    page: Color(0xFFEEF2F8), // Background
    surface: Color(0xFFFBFCFE), // Cards, sheets, panels
    raised: Color(0xFFE3E9F2), // Active rows, inputs
    ink: Color(0xFF0B1422), // Headings, key text, the mark
    copy: Color(0xFF3E4C5E), // Body text
    muted: Color(0xFF566578), // Captions and meta
    accent: Color(0xFF1D4ED8), // Light: one action or one key fact
    onAccent: Color(0xFFFFFFFF), // Text on accent
    accentTint: Color(0xFFE2ECFD), // Solid accent background
    copper: Color(0xFF85533F), // Thin trace lines only, flat, never status or decoration
    copperDeep: Color(0xFF6E412E), // Brushed copper texture, darkest streak
    copperMetal: Color(0xFF85533F), // Brushed copper texture, base (only inside a trace 32 px or wider)
    copperLit: Color(0xFF9C6650), // Brushed copper texture, lightest streak
    stroke: Color(0x260B1422), // Input and divider lines
    hairline: Color(0x140B1422), // Quiet edges
    glass: Color(0xC7FBFCFE), // Floating controls only, max 2 blurs on screen
    success: Color(0xFF296A3B), // Real exception only, with icon and word
    successTint: Color(0xFFDFF6E2), // Solid tint behind success
    error: Color(0xFFA83630), // Real exception only, with icon and word
    errorTint: Color(0xFFFFE8E6), // Solid tint behind error
  );

  @override
  WameedhColors copyWith({Color? page, Color? surface, Color? raised, Color? ink, Color? copy, Color? muted, Color? accent, Color? onAccent, Color? accentTint, Color? copper, Color? copperDeep, Color? copperMetal, Color? copperLit, Color? stroke, Color? hairline, Color? glass, Color? success, Color? successTint, Color? error, Color? errorTint}) => WameedhColors(
        page: page ?? this.page,
        surface: surface ?? this.surface,
        raised: raised ?? this.raised,
        ink: ink ?? this.ink,
        copy: copy ?? this.copy,
        muted: muted ?? this.muted,
        accent: accent ?? this.accent,
        onAccent: onAccent ?? this.onAccent,
        accentTint: accentTint ?? this.accentTint,
        copper: copper ?? this.copper,
        copperDeep: copperDeep ?? this.copperDeep,
        copperMetal: copperMetal ?? this.copperMetal,
        copperLit: copperLit ?? this.copperLit,
        stroke: stroke ?? this.stroke,
        hairline: hairline ?? this.hairline,
        glass: glass ?? this.glass,
        success: success ?? this.success,
        successTint: successTint ?? this.successTint,
        error: error ?? this.error,
        errorTint: errorTint ?? this.errorTint,
      );

  @override
  WameedhColors lerp(WameedhColors? other, double t) {
    if (other == null) return this;
    return WameedhColors(
      page: Color.lerp(page, other.page, t)!,
      surface: Color.lerp(surface, other.surface, t)!,
      raised: Color.lerp(raised, other.raised, t)!,
      ink: Color.lerp(ink, other.ink, t)!,
      copy: Color.lerp(copy, other.copy, t)!,
      muted: Color.lerp(muted, other.muted, t)!,
      accent: Color.lerp(accent, other.accent, t)!,
      onAccent: Color.lerp(onAccent, other.onAccent, t)!,
      accentTint: Color.lerp(accentTint, other.accentTint, t)!,
      copper: Color.lerp(copper, other.copper, t)!,
      copperDeep: Color.lerp(copperDeep, other.copperDeep, t)!,
      copperMetal: Color.lerp(copperMetal, other.copperMetal, t)!,
      copperLit: Color.lerp(copperLit, other.copperLit, t)!,
      stroke: Color.lerp(stroke, other.stroke, t)!,
      hairline: Color.lerp(hairline, other.hairline, t)!,
      glass: Color.lerp(glass, other.glass, t)!,
      success: Color.lerp(success, other.success, t)!,
      successTint: Color.lerp(successTint, other.successTint, t)!,
      error: Color.lerp(error, other.error, t)!,
      errorTint: Color.lerp(errorTint, other.errorTint, t)!,
    );
  }
}

abstract final class WRadius {
  static const double tag = 6;
  static const double chip = 8;
  static const double control = 12;
  static const double card = 16;
  static const double hero = 24;
  static const double sheet = 28;
  static const double stack = 999;
}

abstract final class WSpace {
  static const double s4 = 4;
  static const double s8 = 8;
  static const double s12 = 12;
  static const double s16 = 16;
  static const double s20 = 20;
  static const double s24 = 24;
  static const double s32 = 32;
  static const double s40 = 40;
  static const double s48 = 48;
  static const double s64 = 64;
  static const double s80 = 80;
  static const double s96 = 96;
  static const double s128 = 128;
}

abstract final class WStroke {
  /// Inner detail, the trace weight.
  static const double detail = 1.5;
  /// Contours, the bulb outline weight. Ratio 3:4 from the mark.
  static const double contour = 2;
}

abstract final class WFont {
  static const latin = 'IBM Plex Sans';
  static const arabic = 'IBM Plex Sans Arabic';
  static const mono = 'IBM Plex Mono';
}

/// Font size and line height in logical pixels. Arabic is one step larger and taller, letter spacing 0.
abstract final class WType {
  static const display = (latin: (size: 48.0, height: 52.0), arabic: (size: 50.0, height: 64.0));
  static const largeTitle = (latin: (size: 32.0, height: 40.0), arabic: (size: 33.0, height: 44.0));
  static const title = (latin: (size: 24.0, height: 32.0), arabic: (size: 25.0, height: 34.0));
  static const headline = (latin: (size: 18.0, height: 24.0), arabic: (size: 19.0, height: 26.0));
  static const body = (latin: (size: 16.0, height: 24.0), arabic: (size: 17.0, height: 29.0));
  static const label = (latin: (size: 14.0, height: 20.0), arabic: (size: 15.0, height: 22.0));
  static const caption = (latin: (size: 12.0, height: 16.0), arabic: (size: 13.0, height: 20.0));
}

abstract final class WMotion {
  static const micro = Duration(milliseconds: 150);
  static const microCurve = Cubic(0.2, 0.8, 0.2, 1);
  static const ui = Duration(milliseconds: 180);
  static const uiCurve = Cubic(0.2, 0.8, 0.2, 1);
  static const reveal = Duration(milliseconds: 360);
  static const revealCurve = Cubic(0.2, 0.7, 0.2, 1);
  static const close = Duration(milliseconds: 120);
  static const closeCurve = Cubic(0.2, 0.8, 0.2, 1);
  static const flash = Duration(milliseconds: 900);
  static const flashCurve = Cubic(0.2, 0.7, 0.2, 1);
}

abstract final class WCrop {
  static const double portrait = 2 / 3;
  static const double landscape = 3 / 2;
}
