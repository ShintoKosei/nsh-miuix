import { describe, expect, open, test } from "nsh/test";

describe("nsh-miuix official OS4 gallery", () => {
  test("verifies 9-item rework: Top-Capsule freeze fix, subpage title shift, full-window BottomSheet/Dialog, DropdownPref (W) auto-grow, and narrow Glass bar", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. P0 Freeze fix: Sidebar -> Top Capsule -> switch Icon -> Home -> click Submit -> Restore Sidebar -> click Submit
    await app.press("label:Toggle Sidebar");
    await app.waitFor("label:Show Sidebar");
    await app.press("id:glass-navigation-rail >> label:Icon");
    await app.waitFor("text:Variable Weight (wght)");
    await app.press("id:glass-navigation-rail >> label:Home");
    await app.waitFor("text:Submit");
    await app.press("text:Submit");
    await app.waitFor("text:Click: 1");
    await app.press("label:Show Sidebar");
    await app.waitFor("label:Toggle Sidebar");
    await app.press("text:Click: 1");
    await app.waitFor("text:Click: 2");

    // 2. Subpage `<  Title` linked shift when collapsing Sidebar -> Top Capsule
    await app.press("text:PullToRefresh");
    await app.waitFor("id:subpage-container");
    const expandedTitle = app.layout("id:subpage-container >> id:top-app-bar-title")!;
    await app.press("label:Toggle Sidebar");
    await app.waitFor("label:Show Sidebar");
    const collapsedTitle = app.layout("id:subpage-container >> id:top-app-bar-title")!;
    const capsule = app.layout("id:glass-navigation-rail")!;
    expect(collapsedTitle.x).toBeLessThan(expandedTitle.x - 40);
    expect(collapsedTitle.x + collapsedTitle.width).toBeLessThanOrEqual(capsule.x + 6);
    await app.press("label:Show Sidebar");
    await app.waitFor("label:Toggle Sidebar");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 3. Full-window BottomSheet (O) & (W): non-collapsed body (> 220px) + full 1280px backdrop
    await app.press("text:BottomSheet");
    await app.waitFor("text:BottomSheet (O)");
    await app.press("text:BottomSheet (O)");
    await app.waitFor("text:Allow Dismiss");
    await app.waitFor("text:Enable NestedScroll");
    await app.waitFor("text:SwitchPref");
    const sheetBg = app.layout("id:bottom-sheet-backdrop")!;
    const sheetPanel = app.layout("id:bottom-sheet-panel")!;
    expect(Math.abs(sheetBg.width - 1280)).toBeLessThanOrEqual(3);
    expect(Math.abs(sheetPanel.x + sheetPanel.width * 0.5 - 640)).toBeLessThanOrEqual(3);
    expect(sheetPanel.height).toBeGreaterThan(220);
    await app.keyboard.press("escape");
    await app.waitFor("id:bottom-sheet-panel", { state: "gone" });
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 4. DropdownPref (W) single-line auto-grow width > 280px + outside-click dismiss
    await app.press("id:glass-navigation-rail >> label:Preferences");
    await app.waitFor("text:SwitchPreference");
    await app.scroll("text:SwitchPreference", 1150);
    await app.waitFor("text:DropdownPref (W)");
    await app.press("text:DropdownPref (W)");
    await app.waitFor("id:glass-popup-panel");
    const ddPanel = app.layout("id:glass-popup-panel")!;
    expect(ddPanel.width).toBeGreaterThan(280);
    await app.press("id:glass-popup-backdrop");
    await app.waitFor("id:glass-popup-panel", { state: "gone" });

    // 5. Glass page on narrow 393x852: NO root bottom bar collision + lockstep trailing search button
    await app.press("id:glass-navigation-rail >> label:Glass");
    await app.waitFor("id:glass-page-nav-bar");
    await app.setViewport(393, 852);
    await app.waitFor("id:glass-page-nav-bar");
    expect(app.shows("id:navigation-bar")).toBe(false);
    await app.waitFor("id:nav-bar-trailing-action");
    await app.setViewport(1280, 800);
  }, 60_000);

  test("verifies RichTooltip desktop hover + Got it, TabRow drag-scrub, and post-scroll ColorPalette click accuracy", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. Glass page Segmented TabRow horizontal drag-scrub (Privacy -> Security)
    await app.press("id:glass-navigation-rail >> label:Glass");
    await app.waitFor("text:Privacy");
    await app.waitFor("text:Security");
    const privBox = app.layout("text:Privacy")!;
    const secBox = app.layout("text:Security")!;
    const dx = (secBox.x + secBox.width * 0.5) - (privBox.x + privBox.width * 0.5);
    await app.dragAndHold("text:Privacy", { x: dx, y: 0 });
    expect(app.accessibility("role:tab[Privacy]")?.selected).toBe(true);
    await app.drop();
    await app.waitUntil(() => app.accessibility("role:tab[Security]")?.selected === true);

    // 2. Home page: scroll to RichTooltip -> desktop hover opens -> click "Got it" closes
    await app.press("id:glass-navigation-rail >> label:Home");
    await app.waitFor("text:SearchBar");
    await app.scroll("text:SearchBar", 1200);
    await app.waitFor("label:Rich Tooltip Trigger");
    await app.hover("label:Rich Tooltip Trigger");
    await app.waitFor("text:Rich tooltip");
    await app.waitFor("text:Got it");
    await app.hover("text:Got it");
    await app.wait(220);
    expect(app.shows("text:Rich tooltip")).toBe(true);
    await app.press("text:Got it");
    await app.waitFor("text:Rich tooltip", { state: "gone" });

    // 3. Scroll further down to ColorPalette -> press lower-right quadrant -> verify non-(0,0) hit
    await app.scroll("text:Tooltip", 520);
    await app.waitFor("id:color-palette-grid");
    const grid = app.layout("id:color-palette-grid")!;
    await app.touch([
      {
        id: 1,
        actions: [
          {
            type: "down",
            target: "id:color-palette-grid",
            position: { x: grid.width * 0.78, y: grid.height * 0.78 },
          },
          { type: "up" },
        ],
      },
    ]);
    const ind = app.layout("id:color-palette-grid-indicator")!;
    const relX = (ind.x + ind.width * 0.5) - grid.x;
    const relY = (ind.y + ind.height * 0.5) - grid.y;
    expect(relX).toBeGreaterThan(grid.width * 0.6);
    expect(relY).toBeGreaterThan(grid.height * 0.6);
  });

  test("switches responsively across 3 breakpoints: 1280x800 Rail -> 1000x800 Top Capsule -> 393x852 Floating NavigationBar", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });

    // Stage 1 — Wide desktop (1280x800): unified GlassNavigationRail expanded as left floating sidebar
    await app.waitFor("id:glass-navigation-rail");
    expect(app.shows("id:navigation-bar")).toBe(false);
    expect(app.shows("label:Toggle Sidebar")).toBe(true);
    const wideRail = app.layout("id:glass-navigation-rail")!;
    expect(wideRail.height).toBeGreaterThan(600);

    // Fluid responsive card width: expands past legacy 920px cap on wide 1500px desktop
    await app.setViewport(1500, 800);
    const widePane = app.layout("id:scaffold-main-content")!;
    expect(widePane.width).toBeGreaterThan(1180);
    await app.setViewport(1280, 800);

    // Push Dialog subpage before resizing to verify subpage state survives all 3 viewport transitions
    await app.press("text:Dialog");
    await app.waitFor("text:Dialog (O)");

    // Stage 2 — Medium desktop/tablet (1000x800): same persistent GlassNavigationRail morphs into centered 44px top capsule
    await app.setViewport(1000, 800);
    await app.waitFor("label:Show Sidebar");
    const medRail = app.layout("id:glass-navigation-rail")!;
    expect(medRail.height).toBeLessThanOrEqual(48);
    expect(medRail.x).toBeGreaterThan(150);
    expect(app.shows("id:navigation-bar")).toBe(false);
    expect(app.shows("text:Dialog (O)")).toBe(true);

    // Stage 3 — Narrow mobile phone viewport (393x852): while a subpage (`Dialog`) is open,
    // mobile hides the bottom floating GlassNavigationBar until popping back to a primary tab.
    await app.setViewport(393, 852);
    await app.waitFor("id:glass-navigation-rail", { state: "gone" });
    expect(app.shows("text:Dialog (O)")).toBe(true);
    expect(app.shows("id:navigation-bar")).toBe(false);

    // Pop back to Home on mobile: sidebar toggle is auto-hidden and floating GlassNavigationBar appears
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });
    await app.waitFor("id:navigation-bar");
    expect(app.shows("label:Toggle Sidebar")).toBe(false);

    // Navigate via floating GlassNavigationBar on mobile
    await app.press("label:Settings");
    await app.waitFor("text:Show FPS Monitor");

    // Resize back to wide desktop (1280x800): GlassNavigationRail restores expanded, GlassNavigationBar hides
    await app.setViewport(1280, 800);
    await app.waitFor("id:glass-navigation-rail");
    await app.waitFor("label:Toggle Sidebar");
    await app.waitFor("id:navigation-bar", { state: "gone" });
    const restoredWide = app.layout("id:glass-navigation-rail")!;
    expect(restoredWide.height).toBeGreaterThan(600);
    expect(app.shows("text:Show FPS Monitor")).toBe(true);
  });
});
