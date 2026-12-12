---
name: StellarZIP
description: StellarHub's Orbital design system (observatory glass), with a list of archive contents and a panel of options.
inherits: StellarHub DESIGN.md (the tokens live in ui/theme.slint and ui/parts.slint, translated from base.css)
frame: StellarVisor's glass pages on the sky, one window per archive
---

# StellarZIP design system

## Overview
Everything StellarHub promises holds here: the sky is alive (a starfield that drifts and twinkles, a nebula wash in two
corners), the work sits on dark lit glass in front of it, the brand lives in the details. The CSS of the other apps
becomes Slint: `ui/theme.slint` holds the tokens (`Theme`), `ui/parts.slint` the components, `ui/settings.slint` the
drawer, `ui/app.slint` the window.

## Colors
Deep space: void `#060A14`, deep `#0B1222`, raised layers of ice at 4.5 %, 8.5 % and 13 %, hairlines of ice at 10 % and
20 %. Text in three tiers: ink `#E9EEF7`, mute `#97A3BA`, faint `#7683A0`. Accents: coral `#FF7A66` (the primary action
and the selected thing, once per view) and ice `#9ED6FF` (format chips, focus). States: ok `#7FE0B4`, warn `#F4C26B`,
bad `#FF6B7A`.

## Typography
Unbounded (SemiBold) only for display, at 15 px and up: the brand, the page titles, the settings sections. Onest
(Regular, Medium, SemiBold) for everything else. Sizes: 11.5, 12.5, 13.5 (body), 15, 17, 22, 28.

## Layout
- A top bar of 58 px: the mark and name, the archive's name, new window, sound and settings.
- The page sits 12 px from the window's edges so the sky shows around it; pages are one glass panel (archive) or two
  (new archive: the list and a 360 px options panel).
- Spacing steps 4, 8, 14, 18, 26. Rows are 42 to 48 px; buttons 40 px (30 px compact).

## Elevation and shape
Glass: a vertical sheen from the top, a 1 px line, a rim of light along the top edge and a wide soft shadow. Radii 22
(panels), 14, 9 (controls), 5; chips and toggles are pills.

## Components
- **Primary button**: the coral gradient, dark text, sinks 3.5 % when pressed. One per view.
- **Ghost button**: raised glass, a line, brighter on hover.
- **Chip**: a choice among a few; the chosen one is filled with the coral gradient.
- **Toggle, slider, field**: the toggle is a 40 x 22 pill; the field has an ice ring when focused.
- **Row**: a 34 px icon tile (coral wash for folders), name, size, packed size, date; selected rows are washed in coral.
- **Job card**: a glass card over a dim; a thin coral bar; the result with a check, or the reason in the bad colour.

## Motion
One curve family: arrivals decelerate (`cubic-bezier(.16,1,.3,1)`), controls settle (`.22,1,.36,1`). No bounce. Pages
rise into place (260 to 360 ms) and fade; the settings drawer slides in; controls sink when pressed. Every duration is
multiplied by the animation factor in Settings (minimum is no animation). The stars drift slowly, twinkle softly and stand
still at *Minimum*; *Lighter effects* halves them and drops the glow.

## Sound
StellarHub's Orbital set, embedded in the program, by group (interface, notifications, tasks, system). A view change is
the trackpad click and, a moment later, one of seven swooshes in turn. Nothing plays on every progress step.

## Do's and Don'ts
- Do keep stars in the gutters and glass over the content.
- Do use coral for one thing per view.
- Don't add side stripes, gradient text, glows, blinking dots or a second display face.
- Don't use Unbounded under 15 px or for running text.
