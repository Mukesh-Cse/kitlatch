# Station interaction design

**Design studies for Phase 5.** The product interface will be a native Rust egui/eframe application. The SVGs are reviewable design assets. The four assessment screens use data from the tested HTTP examples. The station name, timing, access, history and confirmation controls illustrate planned behavior.

![Held tray showing four matches and the reversed bearings in A2 and B2. The selected pocket exposes three matching reads of the wrong part.](design/swapped.svg)

## Navigation and primary tasks

Keep just **Inspect** and **History** in the top bar. The station control opens device status, orientation and calibration help. The user menu shows the signed-in role, session expiry, text size and sign-out. Safety-critical actions stay visible to the appropriate user without menus or hover.

1. **Start a kit.** Sign in, choose an assigned station and open a work reference. Show the pinned recipe and a blank two-by-three outline. If an open kit exists, resume it. A mismatched reference requires explicit cancellation with a reason.
2. **Resolve a hold.** Scan, focus the first exception in physical order, and compare the two columns marked Observed and Expected. Select another pocket to inspect its three reads. Correct the physical layout and scan again. The old hold remains in history.
3. **Review a match.** Show all six statuses and the server deadline. “Review and confirm” opens a dialog with reference, recipe, scan time and “I checked this tray”. The default focused action is Back. Require deliberate activation of Confirm after checking the box. Dismiss on expiry, reconnect or superseding result. A successful response shows the immutable receipt and a Start next kit action.
4. **Investigate a return.** History filters by reference and date. Choose two attempts. Highlight changes against the recipe pinned at inspection, including unchanged failures. Reviewers have no write controls. The app preserves the selected attempt on refresh.
5. **Optional spoken question.** While online, hold a clearly labelled push-to-talk control. Show transcription for review and allow cancellation. A permitted read highlights the referenced pockets with their source scan. A stale answer is discarded. Every supported question also has a visible keyboard-accessible path.

### Evidence views

| Situation | Visual treatment | Safe action |
|---|---|---|
| [A2 and B2 exchanged](design/swapped.svg) | Rust-colored cross, text, two observed/expected rows, visible three-frame strip | Check both positions, then Scan again |
| [Missing read](design/unreadable.svg) | Blue exclamation, unknown part silhouette, frame marked No read | Check lighting and visibility |
| [Inconsistent values](design/unstable.svg) | Blue exclamation and all three values, without a guessed part | Check for a moving or overlapping tag |
| [Six matching positions](design/corrected.svg) | Green check plus Match on each pocket, deadline and a review action | Physically verify, then open the confirmation dialog |
| [Earlier and later attempts](design/history.svg) | Timeline and a two-column difference table with the two changed rows emphasized | Read only. No replay button can alter the kit. |

![Three narrow station layouts with a waiting tray, two reversed bearings and a lost connection.](design/compact.svg)

## States that affect trust

| State | Copy and rendering | Controls and recovery |
|---|---|---|
| Empty | “Ready for first scan.” Six neutral outlines. A1 orientation cue. | Scan tray. No old green status survives a kit change. |
| Loading work | “Loading KT-1042.” Preserve the frame of the layout. | Cancel or retry a timed-out fetch. Avoid fake progress percentages. |
| Scanning | “Waiting for camera. Keep tray still.” Show elapsed time and deadline. | Suppress duplicate clicks. After timeout offer a fresh scan. Any earlier evidence is marked historical. |
| No valid registration | “All four corner marks must be visible.” Display the orientation guide. | Adjust mat, then retry. No slot claims. |
| Held | Use an instruction specific to the selected exception. | Correct and rescan. Do not supply an override. |
| Match waiting for review | “All six labels match. Check the tray.” Deadline is visible without relying on motion or color. | A separate review step is required. |
| Saving confirmation | “Checking latest scan.” Disable conflicting actions. | On an ambiguous response, fetch status or replay the same key. No second receipt. |
| Confirmed | Persistent receipt, actor, kit and scan reference. | View history or start next kit. Do not discard the result on a short timer. |
| Offline, expired or stale | “Connection lost”, “Scan expired” or “A newer scan is available.” Remove eligibility immediately. | Reconnect or refresh, then request a new check if needed. No offline writes. |
| Access denied | “This station requires an assigned operator.” | Switch station or user. Do not reveal data from an unassigned station. |
| Speech unavailable | “Voice help unavailable.” Leave the tray untouched. | Continue by keyboard or touch. Hide voice entry when no provider is configured. |

## Component structure and ownership

```text
StationApp
  SessionBar            identity, station, current connection and focus
  InspectView
    JobHeader            kit, recipe revision and scan time
    TrayMap              six PocketButtons, fixed physical rows
    EvidencePanel        exception list, selected readings and guidance
    ActionBar            current permitted action and network status
    ConfirmationDialog   explicit local check tied to a single scan ID
    VoicePanel           optional transcript and referenced read-only evidence
  HistoryView
    KitSearch            date, reference and cursor
    AttemptTimeline      immutable events
    ComparisonTable      before, after, expectation and receipt
```

The UI owns only selection, filters, dialog state, pending operation IDs and an immutable last-known snapshot. It derives buttons from the authorized view. The server independently checks every write. Use stable egui IDs per kit, scan and slot. The network worker sends typed events through a bounded channel and requests repaint on changes. Never block the frame loop on HTTP or audio. A revalidation can renew a time-sensitive view at the same database version. Reject replies for another kit, an older version or an older request generation.

## Design system and accessibility targets

- Use an 8-point spacing rhythm and a 4-point adjustment for dense labels. Keep codes in a monospaced face. Body text starts at 16 logical points, pocket IDs at 24 and the active reference at 32 or larger. Show the full SKU on selection. Wrap long codes without hiding distinguishing suffixes.
- Use ink `#112D35` on mist `#F4F7F6`, white on action teal `#006C5D`, rust `#A4390B` on pale peach `#FFEBDA` for mismatches and blue `#16589B` on `#E1EFFF` for uncertainty. Pair each state with a symbol, text and accessible name. The illustration represents a label lookup, never evidence of package contents.
- At 1140 logical points and above use the side-by-side master and detail layout. From 720 to 1139 place evidence below the tray. Below 720 reduce the tray to a two-by-three map with a separate detail list. At very high scaling show pocket IDs and symbols on the map with complete values in the list. Never transpose the grid. Aim for 48-point touch targets.
- Use Tab between groups, spatial arrows within the grid, Enter or Space to inspect or activate the focused button, Escape to return, and F5 to rescan only when safe. Provide an obvious focus outline distinct from selection. Do not bind a key directly to final confirmation.
- Expose egui widgets through AccessKit. Give a pocket an accessible name such as “A2, mismatch, observed 6202-ZZ, expected 6202-2RS”. Announce a new hold once, avoid reading out every timer tick and return focus after dialog closure. Use ordinary labelled widgets alongside custom painting.
- Verify contrast targets of 4.5:1 for body text and 3:1 for non-text essentials. Test keyboard operation, increased text size, platform screen reader behavior, window resize, glare and reduced motion on actual devices. Calculated text contrast is 13.43:1 for ink on mist, 6.36:1 for white on action teal, 5.73:1 for rust on peach and 6.20:1 for blue on pale blue. A static drawing cannot demonstrate runtime accessibility.

## Portfolio capture checklist

- [ ] Physical mat and camera in a controlled, private setup with A1 at upper left.
- [ ] A real running egui hold for A2 and B2 with both expected codes legible.
- [ ] Actual missing and unstable examples with the three-read strip.
- [ ] Corrected match beside the human confirmation dialog, then the returned receipt.
- [ ] Disconnected or stale client with no enabled sign-off action.
- [ ] History comparison showing the two changed rows and the pinned revision.
- [ ] Compact layout at increased text size and visible keyboard focus.
- [ ] One redacted broker replay with the application result count and CI pass for the same commit.

Label each screenshot with build revision and whether the input was live, recorded or synthetic. Keep the SVG design studies distinguishable from future runtime screenshots.
