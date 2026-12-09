# Concentric Border Radius System

Enforce optically balanced, concentric border radii across all nested UI containers, cards, modals, inputs, badges and buttons. Use whenever designing or coding UI components with nested rounded corners.

Never reuse the same border-radius on a parent container and a nested child element (for example a 12px button inside a 12px card). Matching radii create uneven corner gaps, wider diagonally at the corner than along the straight edges, which makes interfaces look unpolished.

Whenever you create nested rounded elements (cards with buttons, modals with inputs, containers with images or tags), compute the inner radius with the three rules below.

## Core variables

- `R_outer`: the outer container's border-radius, measured from its outside edge.
- `B_outer`: the outer container's border width (0 if borderless).
- `P`: distance from the outer container's inner border edge to the child's outer edge (padding plus any wrapper margin or gap).
- `d`: total edge-to-edge distance from the parent's outer edge to the child's outer edge: `d = B_outer + P`
- `R_own`: the child's default standalone radius when it is not tightly nested.

## The 3-step calculation rule

### Step 1: Share the centre (concentric subtraction)

Every rounded corner is an arc of a circle. For nested corners to share the same centre and keep a uniform gap all the way around the curve, subtract the padding from the outer radius:

    R_inner = R_outer - P

### Step 2: Account for borders

Border-radius is measured from the outside edge of an element's border, while padding is measured from the inside edge. Even a 1px border shifts the centre if ignored. Always include `B_outer` in `d`:

    R_inner = R_outer - B_outer - P = R_outer - d

Example: a card with a 12px radius, 1px border and 4px padding needs an inner button radius of 12 - 1 - 4 = 7px.

### Step 3: Clamp and ease at large paddings (the exception)

Pure subtraction breaks down as padding grows: `R_inner` shrinks toward 0 (overly sharp inner corners), and eventually the two edges sit too far apart to read as a paired corner. Apply this piecewise rule based on `d`:

1. Tightly nested, `d <= 0.5 * R_outer`: stay strictly concentric.

       R_inner = R_outer - d

2. Minimum floor, `0.5 * R_outer < d <= 1.25 * R_outer`: never drop below half of the outer radius.

       R_inner = 0.5 * R_outer

3. Transition zone, `1.25 * R_outer < d < 2 * R_outer`: ease linearly from the floor back to the child's standalone radius.

       R_inner = 0.5 * R_outer + ((d - 1.25 * R_outer) / (0.75 * R_outer)) * (R_own - 0.5 * R_outer)

4. Independent corners, `d >= 2 * R_outer`: the elements are far enough apart that they no longer read as a pair. Use the child's normal standalone radius.

       R_inner = R_own

## Worked examples

| Parent radius | Border + padding (d) | Child standalone | Child radius | Why |
| --- | --- | --- | --- | --- |
| 12 | 1 + 4 = 5 | 8 | 7 | d <= 6, strictly concentric |
| 33 (pill tab bar) | 1 + 6 = 7 | 12 | 26 | tab item inside a pill bar |
| 24 | 1 + 8 = 9 | 12 | 15 | button inside a floating action bar |
| 16 | 1 + 12 = 13 | 12 | 8 | floor at half the card radius |
| 16 | 26 | 12 | 10 | halfway through the transition zone |
| 16 | 32 or more | 12 | 12 | independent corners |

## Details that also follow from the rule

- **Strokes drawn inside a shape** (inner borders, focus rings drawn inset, highlight rims) use `radius - strokeWidth / 2` for their own path, or the stroke stops being concentric.
- **Focus rings drawn outside** a control use `radius + offset`, for the same reason in the other direction.
- **Pills nest automatically.** A pill inside a pill with equal padding all round stays concentric, because both radii are half their heights.
- **The outermost shape is the screen.** On phones with rounded displays, a floating bar or card inset from the screen edge uses `deviceCornerRadius - inset` (Android 12+ reports the display corner radius; on iOS use a per-model table, fallback about 44pt).
- **Images and thumbnails clipped inside a card** follow the rule like any other child.
- **Never hard-code an inner radius.** Every component that holds another rounded component computes it from its own radius, border and padding.

## CSS implementation

```css
.card {
  --r-outer: 12px;
  --b-outer: 1px;
  --pad: 4px;
  --d: calc(var(--b-outer) + var(--pad));

  border-radius: var(--r-outer);
  border: var(--b-outer) solid var(--border-color);
  padding: var(--pad);
}

.card-child {
  /* Concentric when tight, floored at 50% of --r-outer */
  border-radius: max(calc(var(--r-outer) * 0.5), calc(var(--r-outer) - var(--d)));
}
```

The CSS version covers rules 1 and 2. Use the function below when padding can be large enough to reach the transition zone.

## Function (any language)

```js
function concentric(outer, d, own = outer * 0.5) {
  if (d <= 0.5 * outer) return outer - d;          // tightly nested
  if (d <= 1.25 * outer) return 0.5 * outer;       // floor
  if (d < 2 * outer) {                              // ease back to own
    return 0.5 * outer + ((d - 1.25 * outer) / (0.75 * outer)) * (own - 0.5 * outer);
  }
  return own;                                       // independent
}
```

```dart
double concentric(double outer, double d, {double? own}) {
  final o = own ?? outer * 0.5;
  if (d <= 0.5 * outer) return outer - d;
  if (d <= 1.25 * outer) return 0.5 * outer;
  if (d < 2 * outer) {
    return 0.5 * outer + ((d - 1.25 * outer) / (0.75 * outer)) * (o - 0.5 * outer);
  }
  return o;
}
```

## Checklist

- [ ] No child shares its parent's radius
- [ ] Every inner radius is computed from parent radius, border width and padding
- [ ] Inset strokes use radius minus half the stroke width
- [ ] Floating elements inset from the screen are concentric with the display corners
- [ ] Large paddings use the floor, transition or standalone radius instead of going sharp
