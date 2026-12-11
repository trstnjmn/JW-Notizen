# Mechanics sheet — Theokratische Notizen 3.3.4

## How this was read (deep mode)

The target is a **Capacitor/React Android app**, not native machine code. The Ghidra-backed
tools (`native_functions_list`, `native_strings_find`, `core_feature_find`,
`native_function_pseudocode`) refuse it with *"An Android app is not native machine code"*
(see capture/README.md and `core_target_triage` evidence `ev_d2a373ba…`). The code that
implements the features the person cares about is therefore decompiled/restored from:

* `js_sources_restore` on `assets/public/assets` → readable copy of
  `index-BVmk6cNZ.js` (3,166,703 bytes) and 10 other scripts (`ev_c7984e7c…`).
  **Function addresses in this sheet are `bundle:line` + function name** of that
  restored file (e.g. `index-BVmk6cNZ.js:31371 _Le`).
* `js_app_map` / `core_evidence_browse` on the web bundle: 72 routes, 39 endpoints,
  129 storage facts (`ev_e0d3aca8…`, `ev_2c5bb60f…`, `ev_c5076b98…`, `ev_c507…`).
* `android_method_show` for `Lorg/jwnotes/app/MainActivity;->onCreate(Landroid/os/Bundle;)V`
  decodes the Dalvik bytecode of the launcher (`ev_3166ca1b…`), `android_class_show`
  (`ev_6f721a66…`) and `android_package_show` (`ev_94ee8923…`).
* `android_resources_read` on `config.de.apk` (`ev_fc74c8a8…`) and the CSS
  `index-CYcgxmXT.css` from the APK inventory.
* The five German reference pictures (Play-Store screenshots) and the German
  Play Store listing the person supplied.

## Identity and platform

| Value | Source |
| --- | --- |
| package `org.jwnotes.app`, version `3.3.4` (code 334), minSdk 24, targetSdk 36 | `ev_94ee8923…` manifest |
| Launcher `org.jwnotes.app.MainActivity` extends `com.getcapacitor.BridgeActivity`; installs splash screen, registers `GmsCheckPlugin` and `SafeAreaInsetsPlugin`, disables WebView zoom, sets WebView background to white (-1) | `ev_3166ca1b…` `MainActivity.onCreate` offsets 0x0000–0x005e |
| splash colour `#121212`, duration 0, no spinner | `ev_46bc3dbc…` capacitor.config.json |
| App is a webview: `server.hostname = app.jwnotes.org`, Supabase `taesayzfwwnmneiyekrh.supabase.co` | `ev_46bc3dbc…`, `ev_c5076b98…` |

## Appearance (dark theme, from `index-CYcgxmXT.css` `.dark` block)

| Rule | Value |
| --- | --- |
| background | HSL(0 0% 7%) = `#121212` |
| card / panel | HSL(0 0% 9%) = `#171717` |
| secondary | HSL(0 0% 12%) = `#1f1f1f` |
| border | HSL(0 0% 15%) = `#262626` |
| primary / accent orange | HSL(20 100% 58%) = `#ff7029`; hover HSL(20 100% 50%) = `#ff5500` |
| foreground | HSL(210 17% 95%) = `#f0f2f4` |
| muted foreground | HSL(210 15% 65%) = `#98a6b3` |
| destructive | HSL(0 84% 60%) = `#ef4343` |
| radius | `.75rem` (12 px at 16 px root) |
| font | Jost, bundled locally via @fontsource (weights 300–800); rebuilt here with an open geometric sans |
| root font size | `calc(16px * var(--ui-scale))` — `index-BVmk6cNZ.js:31462 jLe` |

## Settings and rules (restored JS)

| Rule | Value | Function address |
| --- | --- | --- |
| default theme | `dark`, key `theme` in localStorage | `index-BVmk6cNZ.js:31334` (`x.useState callback@955`) |
| note text sizes | `[12, 14, 16, 18, 20, 24, 28]` px; default **16** (index 2); nearest-value lookup; CSS var `--notes-font-size`; key `notes_font_size` | `index-BVmk6cNZ.js:31365 eg`, `31371 wLe`, `31378 PO`, `31382 _Le` |
| UI scale | `[90, 95, 100, 105, 110]` %; default **100**; `--ui-scale = value/100`, root `16px * scale`; key `ui_scale` | `index-BVmk6cNZ.js:31441 _h`, `31444 S9`, `31467 jLe`, `31455 G_` |
| furigana toggle | key `hide_furigana` | `index-BVmk6cNZ.js:32259` |
| local offline DB | IndexedDB **`jwnotes-offline`**, version **4**, stores `notes`, `convention_user_notes`, `convention_day_notes`, `circuit_assembly_user_notes`, `circuit_assembly_program_notes`, `categories`, `outbox`, `meta`, `readCache`; most stores index `by-user` on `user_id` | `index-BVmk6cNZ.js:29583 p9/RDe`, `29586 Ln` |
| soft-delete | records carry `_deleted`, reads filter them out | `index-BVmk6cNZ.js:29638 dl`, `29641 fl` |
| offline claim timeout | `6e4` ms (60 s) | `index-BVmk6cNZ.js:29579 qoe` |
| translations | loaded at runtime from Supabase table `translations_meta`, cached under `jwnotes_i18n_v3_{ns}_{lang}` and version key `jwnotes_i18n_version`; preferred language key `jwnotes_preferred_lang` | `ev_8e22a450…` (`eu.clearCache`, `wDe`), `ev_2c5bb60f…` |
| German resources | `config.de.apk` contains only Android library strings (e.g. `Suchen…`, `Zurück`, `Speichern`); app UI German text is **not** in the shipped artifact | `ev_fc74c8a8…` |

## Notes, categories and demo content

| Rule | Value | Function address |
| --- | --- | --- |
| default categories (4) | `cat-study` (sort 0, 📖), `cat-meeting` (1, 🎤), `cat-ministry` (2, 🌍), `cat-thoughts` (3, 💭); Italian fallbacks *Studio personale / Adunanze / Ministero / Riflessioni*; German names in the pictures: **Persönliches Studium / Zusammenkünfte / Dienst / Gedanken** | `index-BVmk6cNZ.js:30337 gae` |
| demo user | `demo-user-0000`, `demo@jwnotes.app`, "Demo User" | `index-BVmk6cNZ.js:30324 tLe` |
| demo date anchor | `2026-05-13T10:00:00.000Z`; `cn(n)` subtracts `n` days | `index-BVmk6cNZ.js:30326 cn` |
| demo notes | **8** notes, `note-1 … note-8`, 2 per category, `created_at = cn(1..8)`, `event_date: null`, `deleted_at: null`; HTML content with `<h2>`, `<strong>`, `<ul>/<ol>`, `<blockquote>` | `index-BVmk6cNZ.js:30377 yae`, `30374 nLe` |
| note fields | `id`, `user_id`, `category_id`, `title`, `content` (HTML), `event_date`, `created_at`, `updated_at`, `deleted_at` | `index-BVmk6cNZ.js:30377 yae` |
| editor | TipTap/ProseMirror with heading levels 1–3, bold, italic, underline, multi-color mark, lists, indent, blockquote, drawing, read mode, placeholder; autosaves HTML via `onUpdate` | `index-BVmk6cNZ.js:80446 rI`, `75240` toolbar |
| shortcuts | Ctrl+B / Ctrl+I / Ctrl+U, Ctrl+Z undo, Shift+Ctrl+Z and Ctrl+Y redo | `index-BVmk6cNZ.js:69356`, `69820`, `72028`, `73092` |
| Bible references | extensions detect book names + `chapter:verse` in editor text; verses cached as `verse_v1:{lang}:{…}`; verse lookup through `wol.jw.org` / `bible-mirror-fetch` | `index-BVmk6cNZ.js:80446`, `1179`, `ev_c5076b98…` |
| drawing colours | recent colours key `jwnotes_drawing_recent_colors` | `ev_2c5bb60f…` (`Xj`, `GG` at 1178) |
| search | i18n keys `search_notes`, `section_name_placeholder`, `note_title_placeholder`, `editor_placeholder` | `index-BVmk6cNZ.js:56373`, `80446`, `80668` |

## Programs (server data, demo structure)

| Rule | Value | Function address |
| --- | --- | --- |
| demo program | `demo-program-1`, year **2026**, title fallback *Congresso Internazionale 2026* | `index-BVmk6cNZ.js:30470 rLe` |
| congress days | 3: `Freitag / Samstag / Sonntag` (fallbacks Venerdì/Sabato/Domenica), `day_order` 1–3, each with `theme_text` | `index-BVmk6cNZ.js:30478 iLe` |
| sessions | `VORMITTAG` / `NACHMITTAG` (fallback Mattino/Pomeriggio), `session_order` 1,2 | `index-BVmk6cNZ.js:30508 sLe`; `circuit.section.morning/afternoon` keys |
| program parts | `title`, `time` (`9:30`, `10:00`, `11:00` in demo), `part_type` (`talk`, `symposium`), `bible_refs`, `sort_order`, `session_id`, `parent_part_id` | `index-BVmk6cNZ.js:30523 oLe` |
| per-part notes | separate stores `convention_user_notes` (`by-part`) and `convention_day_notes` (`by-day`); circuit assemblies analogous | `index-BVmk6cNZ.js:29586 Ln` |
| programs API | `POST …/functions/v1/programs-api`, `scrape-convention-program`, `scrape-circuit-assembly` | `ev_c5076b98…` |
| reference picture | "Ewiges Glück 2026", day tabs Freitag/Samstag/Sonntag, `Nach Teil` button, `Notizen des Tages`, `VORMITTAG`, parts `9:20 Musikvideo`, `9:30 Lied 160 und Gebet`, `9:40 VORTRAG DES VORSITZENDEN: Ist ewiges Glück möglich?`, note placeholder `Schreibe deine Notizen hier...` | reference/picture-2.webp (observed) |

## Accounts, premium and sync

| Rule | Value | Source |
| --- | --- | --- |
| cloud account | Supabase auth (Google/Apple social login), token storage `supabase.auth.token`, `user_preferences`, `user_donations` tables | `ev_c5076b98…`, `ev_2c5bb60f…`, capacitor.plugins.json `ev_5cc43749…` |
| paid plan | **No paid "Premium" plan that unlocks features**: "All core functionality is available free of charge; the Service does not offer a paid \"Premium\" plan that unlocks additional features." | `index-BVmk6cNZ.js:133995` (terms text), `ev_c7984e7c…` |
| in-app purchases | voluntary donations via RevenueCat / Stripe, entitlement `supporter`, offerings `donations_default`, monthly/annual intervals | `index-BVmk6cNZ.js:128372`, `130884`, `131068` |
| user data export | **not present**: the only "Export ZIP" is an admin tool for store screenshots (`y4t`/`O` at `index-BVmk6cNZ.js:1353`); user data goes through Supabase sync | `ev_3b6f5bd2…` |

## What the rebuild implements (person's request)

* German-only UI ("Notizen", "Bereiche", "Kongresse", "Kreiskongresse", "Hilfe", "Aktuell", "Premium freigeschaltet", "Daten exportieren / importieren").
* All features unlocked from the start, no login, no paywall, no network calls.
* Local JSON storage instead of Supabase/IndexedDB sync; export/import of notes, categories, program notes and settings is an **estimated / new** design (no evidence of an original format): one versioned JSON document (version 1).
* Program content for 2026 is **estimated**: sample rows reconstructed from the reference pictures plus the demo program structure; the live rows are served by the original's API and are not in the artifact.
* Layout and colours rebuilt from the CSS values and the five pictures; the book logo/brand name replaced by a neutral open-book shape and the word "Notizen".
