import { describe, expect, open, test } from "nsh/test";
import { Icons } from "nsh-miuix";

describe("nsh-miuix official OS4 gallery", () => {
  test("navigates Home cascading menus, TopNavigationCapsule, Snackbar, and primary Glass/Preferences routes", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });

    // 1. Starts on Home page with unified floating GlassNavigationRail (expanded left sidebar)
    await app.waitFor("id:glass-navigation-rail");
    expect(app.shows("id:navigation-bar")).toBe(false);
    const expandedRail = app.layout("id:glass-navigation-rail")!;
    expect(expandedRail.width).toBeGreaterThanOrEqual(240);
    expect(expandedRail.width).toBeLessThanOrEqual(260);
    expect(expandedRail.height).toBeGreaterThan(600);
    await app.waitFor("text:SearchBar");
    await app.waitFor("text:BreadcrumbBar");
    await app.waitFor("text:ColorPalette");
    // Verify TabRow tab labels are rendered visibly (not blank pills)
    await app.waitFor("text:Tab 1");
    await app.waitFor("text:Tab 2");
    await app.waitFor("text:Tab 3");

    // 2. Top-right Options circular button opens frosted glass menu & cascades View mode in-place
    await app.press("label:Options");
    await app.waitFor("text:Sort by capture date");
    await app.waitFor("text:Collapse On Selection");
    await app.press("text:View mode");
    await app.waitFor("text:Group by date");
    await app.waitFor("text:Compact");
    // Parent items stay visible (dimmed) and switching directly to sibling Filter renders cleanly
    expect(app.shows("text:Sort by capture date")).toBe(true);
    await app.press("text:Filter");
    await app.waitFor("text:All items");
    await app.press("text:View mode");
    await app.waitFor("text:Compact");
    await app.press("text:Compact");
    await app.waitFor("text:Compact", { state: "gone" });

    // Top-right More circular button opens multi-selection menu & outside-click dismisses cleanly
    await app.press("label:More");
    await app.waitFor("text:Selection 1");
    await app.waitFor("text:Multi selection 1");
    await app.press("text:Multi selection 1");
    await app.press("id:glass-popup-backdrop");
    await app.waitFor("text:Selection 1", { state: "gone" });

    // 3. Collapse unified GlassNavigationRail -> same persistent container morphs into centered 44px top capsule; Show Sidebar restores it
    await app.press("label:Toggle Sidebar");
    await app.waitFor("label:Show Sidebar");
    const collapsedRail = app.layout("id:glass-navigation-rail")!;
    expect(collapsedRail.height).toBeLessThanOrEqual(48);
    expect(collapsedRail.width).toBeGreaterThan(280);
    expect(collapsedRail.x).toBeGreaterThan(200);
    await app.press("label:Show Sidebar");
    await app.waitFor("label:Toggle Sidebar");
    const restoredRail = app.layout("id:glass-navigation-rail")!;
    expect(restoredRail.height).toBeGreaterThan(600);
    expect(restoredRail.x).toBeLessThan(24);

    // Inline Button click counter works
    await app.press("text:Submit");
    await app.waitFor("text:Click: 1");

    // 4. Push/Pop subpage: Snackbar -> Action -> Undo -> Back
    await app.press("text:Snackbar");
    await app.waitFor("id:subpage-container");
    await app.waitFor("text:Short (4s)");
    await app.press("text:Action");
    await app.waitFor("text:This message has an action button.");
    await app.press("text:Undo");
    await app.waitFor("text:Action: Undo");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });
    await app.waitFor("text:Click: 1");

    // 5. Primary sidebar Glass & Preferences routes have NO back arrow; pushed Home card DOES show Back
    await app.press("id:glass-navigation-rail >> label:Glass");
    await app.waitFor("text:Sound");
    await app.waitFor("text:Haptics");
    await app.waitFor("text:Bluetooth stack log");
    await app.waitFor("text:Show Half BottomSheet");
    expect(app.shows("label:Back")).toBe(false);

    await app.press("id:glass-navigation-rail >> label:Preferences");
    await app.waitFor("text:SwitchPreference");
    expect(app.shows("label:Back")).toBe(false);

    await app.press("id:glass-navigation-rail >> label:Home");
    await app.waitFor("text:Glass Component");
    await app.press("text:Glass Component");
    await app.waitFor("id:subpage-container");
    await app.waitFor("label:Back");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });
  }, 60_000);

  test("navigates Icon right-pane GlassDialog, Color, TextStyle, Settings, ThemeSettings, About, and Licenses", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 6. IconPage: click an icon cell -> frosted GlassDialog centered in FULL window (covering sidebar)
    await app.press("id:glass-navigation-rail >> label:Icon");
    await app.waitFor("text:Variable Weight (wght)");
    await app.waitFor("text:330");
    await app.press("label:Add");
    await app.waitFor("text:Demibold");
    await app.waitFor("text:Close");
    expect(app.shows("Copy Name")).toBe(false);
    const dlgBackdrop = app.layout("id:dialog-backdrop");
    const dlgLayout = app.layout("id:dialog-panel");
    expect(dlgBackdrop).not.toBeNull();
    expect(dlgLayout).not.toBeNull();
    expect(Math.abs(dlgBackdrop!.width - 1280)).toBeLessThanOrEqual(2.5);
    const dlgCx = dlgLayout!.x + dlgLayout!.width * 0.5;
    expect(Math.abs(dlgCx - 640)).toBeLessThanOrEqual(3.0);
    await app.press("text:Close");
    await app.waitFor("text:Demibold", { state: "gone" });

    // IconPage floating GlassSearchOverlay opens, closes, and REOPENS cleanly (no disposed handle!)
    await app.press("label:Search icons");
    await app.waitFor("id:icon-search-overlay");
    await app.press("label:Close search");
    await app.waitFor("id:icon-search-overlay", { state: "gone" });
    await app.press("label:Search icons");
    await app.waitFor("id:icon-search-overlay");
    await app.press("label:Close search");
    await app.waitFor("id:icon-search-overlay", { state: "gone" });

    // 7. Color, TextStyle, Settings -> ThemeSettings (1:1 visual cards + Global Scale, no Surface Style)
    await app.press("id:glass-navigation-rail >> label:Color");
    await app.waitFor("text:Light Theme Colors");
    await app.waitFor("text:Dark Theme Colors");

    await app.press("id:glass-navigation-rail >> label:TextStyle");
    await app.waitFor("text:/天地玄黄/");

    await app.press("id:glass-navigation-rail >> label:Settings");
    await app.waitFor("text:Show FPS Monitor");
    await app.press("text:Theme Settings");
    await app.waitFor("text:Light Mode");
    await app.waitFor("text:Dark Mode");
    await app.waitFor("text:Enable Squircle Shapes");
    await app.waitFor("text:Enable Blur Effect");
    await app.waitFor("text:Enable Scroll End Haptic");
    await app.waitFor("text:Global Scale");
    expect(app.shows("Surface Style")).toBe(false);
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 8. Settings -> Layout explicit user override: force Show NavigationBar on wide desktop
    await app.press("text:Show NavigationBar");
    await app.waitFor("id:navigation-bar");
    await app.press("text:Reset Navigation to Responsive Auto");
    await app.waitFor("id:navigation-bar", { state: "gone" });

    // 9. Settings -> About subpage -> Background Effect sheet + Third Party Licenses subpage
    await app.press("text:About");
    await app.waitFor("text:Miuix for NSH");
    await app.waitFor("text:v0.1.3");
    await app.waitFor("text:Documentation");
    await app.press("label:Background Effect");
    await app.waitFor("text:Effect Variant");
    await app.waitFor("text:Full Screen Background");
    await app.keyboard.press("escape");
    await app.waitFor("text:Effect Variant", { state: "gone" });
    await app.press("text:Third Party Licenses");
    await app.waitFor("text:compose-miuix-ui/miuix");
    await app.waitFor("text:longbridge/nsh");
    await app.waitFor("text:Xiaomi MiSans");
    expect(app.shows("miuix-icons-symbol")).toBe(false);
    expect(app.shows("nsh-core & nsh-base")).toBe(false);
    await app.press("label:Back");
    await app.waitFor("text:Miuix for NSH");
    await app.press("label:Back");
  }, 60_000);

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

  test("verifies Preferences grouped dividers, Spinner Dialog swatches/checkmarks/secondary OK, OverlayDropdownPopup, and Foreground Blur", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. Navigate to Preferences via sidebar
    await app.press("id:glass-navigation-rail >> label:Preferences");
    await app.waitFor("text:SwitchPreference");

    // Scroll down to Dropdown & Spinner sections
    await app.scroll("text:SwitchPreference", 1150);
    await app.waitFor("text:Grouped DropdownPref (O)");

    // Grouped DropdownPref: real HorizontalDivider, zero "Group A", independent multi-group selection
    await app.press("text:Grouped DropdownPref (O)");
    await app.waitFor("text:Option A-2");
    expect(app.shows("text:Group A")).toBe(false);
    expect(app.layout("id:dropdown-group-divider >> nth=0")).not.toBeNull();
    await app.press("text:Option A-2");
    await app.press("text:Option B-3");
    await app.keyboard.press("escape");
    await app.waitFor("text:Option A-2", { state: "gone" });

    // Scroll to Spinner Dialog & Dropdown Popup / Dialog sections
    await app.scroll("text:Grouped DropdownPref (O)", 620);
    await app.waitFor("text:As Dialog (O) (Collapsed) >> nth=0");
    await app.press("text:As Dialog (O) (Collapsed) >> nth=0");
    await app.waitFor("id:dialog-panel");
    await app.waitFor("id:dialog-confirm-secondary");
    const swatchBox = app.layout("id:spinner-dialog-swatch >> nth=0")!;
    const checkBox = app.layout("id:spinner-dialog-check >> nth=0")!;
    const optTitleBox = app.layout("id:dialog-panel >> text:Option 1")!;
    expect(swatchBox.x).toBeLessThan(optTitleBox.x);
    expect(checkBox.x).toBeGreaterThan(optTitleBox.x);
    await app.press("id:dialog-confirm-secondary");
    await app.waitFor("id:dialog-panel", { state: "gone" });

    // OverlayDropdownPopup opens compact non-Dialog popup (not dialog-panel)
    await app.scroll("text:As Dialog (O) (Collapsed) >> nth=0", 520);
    await app.waitFor("text:OverlayDropdownPopup");
    await app.press("text:OverlayDropdownPopup");
    await app.waitFor("text:Date");
    expect(app.shows("id:dialog-panel")).toBe(false);
    await app.press("text:Date");
    await app.waitFor("text:Sort by Date · select to close");

    // WindowDropdownDialog ("Sort and order"): HorizontalDivider + right checkmark + light-gray Done
    await app.press("text:WindowDropdownDialog");
    await app.waitFor("text:Sort and order");
    await app.waitFor("id:dropdown-dialog-divider");
    await app.waitFor("id:dropdown-dialog-check >> nth=0");
    await app.waitFor("id:dialog-confirm-secondary");
    await app.press("id:dialog-confirm-secondary");
    await app.waitFor("text:Sort and order", { state: "gone" });

    // 2. Foreground Blur page mounts BgEffectSurface cleanly without crash
    await app.press("id:glass-navigation-rail >> label:Home");
    await app.waitFor("text:SearchBar");
    await app.scroll("text:SearchBar", 2400);
    await app.waitFor("text:Foreground Blur");
    await app.press("text:Foreground Blur");
    await app.waitFor("text:Effect Variant");
    await app.waitFor("text:Dynamic Background");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });
  }, 60_000);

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

  test("verifies 7-item polish: concentric capsules, Foreground Blur -> IconPage Group A full 32 bounds, Home Other 4 routes, and Volume row enclosing Slider", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. Collapsed GlassNavigationRail (1000x800): 44x44 toggle at left=6, top=0 (`GlassNavigationRail.kt:381`),
    //    items starting at x=50, and concentric 3px top/bottom/right insets for active indicator.
    await app.setViewport(1000, 800);
    await app.waitFor("label:Show Sidebar");
    await app.wait(450);
    await app.waitFor("id:glass-rail-toggle");
    await app.waitFor("id:glass-rail-indicator");
    const railCap = app.layout("id:glass-navigation-rail")!;
    const railToggle = app.layout("id:glass-rail-toggle")!;
    const railFirst = app.layout("id:glass-rail-indicator")!;
    const rTop = railFirst.y - railCap.y;
    const rBot = (railCap.y + railCap.height) - (railFirst.y + railFirst.height);
    const rToggleLeft = railToggle.x - railCap.x;
    const rFirstX = railFirst.x - railCap.x;
    expect(Math.abs(rTop - rBot)).toBeLessThanOrEqual(1.0);
    expect(Math.abs(railToggle.width - 44.0)).toBeLessThanOrEqual(1.0);
    expect(Math.abs(railToggle.height - 44.0)).toBeLessThanOrEqual(1.0);
    expect(Math.abs(rToggleLeft - 6.0)).toBeLessThanOrEqual(1.0);
    expect(Math.abs(rFirstX - 50.0)).toBeLessThanOrEqual(1.5);

    await app.press("id:glass-navigation-rail >> label:Settings");
    await app.wait(450);
    const railLast = app.layout("id:glass-rail-indicator")!;
    const rRight = (railCap.x + railCap.width) - (railLast.x + railLast.width);
    expect(Math.abs(rTop - rRight)).toBeLessThanOrEqual(1.0);

    // Narrow mobile (393x852): floating GlassNavigationBar concentric 4-side insets at first ("Home") & last ("Settings")
    await app.setViewport(393, 852);
    await app.waitFor("id:glass-nav-bar-capsule");
    await app.waitFor("id:glass-nav-bar-indicator");
    await app.wait(450);
    const barCap = app.layout("id:glass-nav-bar-capsule")!;
    const barLast = app.layout("id:glass-nav-bar-indicator")!;
    const bTop = barLast.y - barCap.y;
    const bBot = (barCap.y + barCap.height) - (barLast.y + barLast.height);
    const bRight = (barCap.x + barCap.width) - (barLast.x + barLast.width);
    expect(Math.abs(bTop - bBot)).toBeLessThanOrEqual(1.0);
    expect(Math.abs(bTop - bRight)).toBeLessThanOrEqual(1.0);

    await app.press("id:glass-nav-bar-capsule >> label:Home");
    await app.wait(450);
    const barFirst = app.layout("id:glass-nav-bar-indicator")!;
    const bLeft = barFirst.x - barCap.x;
    expect(Math.abs(bTop - bLeft)).toBeLessThanOrEqual(1.0);

    // Restore wide desktop 1280x800
    await app.setViewport(1280, 800);
    await app.waitFor("label:Toggle Sidebar");

    // 2. Scroll Home -> visit Foreground Blur -> back -> verify all 4 Other subtitles & distinct routes
    await app.waitFor("text:SearchBar");
    await app.scroll("text:SearchBar", 2800);
    await app.waitFor("text:Foreground Blur");
    await app.press("text:Foreground Blur");
    await app.waitFor("text:Effect Variant");
    await app.wait(120);
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // Verify all 4 Other entries have exact official subtitles and open 4 distinct pages
    await app.scroll("text:Foreground Blur", 600);
    await app.waitFor("text:Navigate to a Navigation Page");
    await app.waitFor("text:Navigate to a MultiScaffold Page");
    await app.waitFor("text:A NavDisplay nested inside an entry");
    await app.waitFor("text:Fling to the bottom, then fling again");

    await app.press("text:Navigation test");
    await app.waitFor("text:Navigate Test 1");
    await app.waitFor("text:Continuous depth");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    await app.press("text:MultiScaffold Test");
    await app.waitFor("text:Multi-Scaffold Test");
    await app.waitFor("text:Top Left");
    await app.waitFor("text:Bottom Right");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    await app.press("text:Nested Navigation Test");
    await app.waitFor("text:Nested Navigation");
    await app.waitFor("text:Level 1");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    await app.press("text:Overscroll + Load More Test");
    await app.waitFor("text:Overscroll + Load More");
    await app.waitFor("text:Item 1");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 3. Switch from scrolled Home to IconPage -> ALL Group A icons (32 icons) MUST have non-empty visible Bounds!
    await app.press("id:glass-navigation-rail >> label:Icon");
    await app.waitFor("text:Variable Weight (wght)");
    const groupA = Icons.names().filter((n) => n.startsWith("A"));
    expect(groupA.length).toBeGreaterThanOrEqual(30);
    await app.waitFor(`id:icon-cell-${groupA[0]}`);
    await app.wait(120);
    for (const iconName of groupA) {
      const box = app.layout(`id:icon-cell-${iconName}`);
      expect(box).not.toBeNull();
      expect(box!.width).toBeGreaterThan(10);
      expect(box!.height).toBeGreaterThan(10);
    }

    // 4. Preferences -> Volume composite row encloses inner Slider Bounds cleanly
    await app.press("id:glass-navigation-rail >> label:Preferences");
    await app.waitFor("text:SwitchPreference");
    await app.scroll("text:SwitchPreference", 950);
    await app.waitFor("id:volume-preference-row");
    await app.waitFor("id:volume-slider");
    const volRow = app.layout("id:volume-preference-row")!;
    const volSlider = app.layout("id:volume-slider")!;
    expect(volSlider.x).toBeGreaterThanOrEqual(volRow.x - 1);
    expect(volSlider.y).toBeGreaterThanOrEqual(volRow.y - 1);
    expect(volSlider.x + volSlider.width).toBeLessThanOrEqual(volRow.x + volRow.width + 1);
    expect(volSlider.y + volSlider.height).toBeLessThanOrEqual(volRow.y + volRow.height + 1);
  }, 60_000);

  test("verifies Monet crash immunity, Hover audit, 3-state Badge, FloatingToolbar/FAB placement, and Swipe Back", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. IconPage grid cells use lightweight zero-AnimatedValue CSS `:hover` views (no heavy MorphTrigger overlay)
    await app.press("id:glass-navigation-rail >> label:Icon");
    await app.waitFor("id:icon-cell-Add");
    expect(app.shows("id:icon-cell-Add >> id:miuix-indication-hover")).toBe(false);

    // 2. Settings -> Theme Settings: Monet Key Color & Palette Style switching never crashes + Hover audit
    await app.press("id:glass-navigation-rail >> label:Settings");
    await app.waitFor("text:Theme Settings");
    await app.press("text:Theme Settings");
    await app.waitFor("id:theme-mode-card-light");
    expect(app.shows("id:theme-mode-card-light >> id:miuix-indication-hover")).toBe(false);
    expect(app.shows("id:theme-mode-card-dark >> id:miuix-indication-hover")).toBe(false);

    // Enable Monet and switch Key Color & Palette Style through OS4 GlassDropdownPopup without crash
    await app.press("text:Monet Dynamic Color");
    await app.waitFor("text:Key Color");
    await app.press("text:Key Color");
    await app.waitFor("id:glass-popup-panel");
    await app.press("id:glass-popup-panel >> text:Green");
    await app.waitFor("id:glass-popup-panel", { state: "gone" });

    await app.press("text:Key Color");
    await app.waitFor("id:glass-popup-panel");
    await app.press("id:glass-popup-panel >> text:Purple");
    await app.waitFor("id:glass-popup-panel", { state: "gone" });

    await app.press("text:Palette Style");
    await app.waitFor("id:glass-popup-panel");
    await app.press("id:glass-popup-panel >> text:Cmf");
    await app.waitFor("id:glass-popup-panel", { state: "gone" });
    await app.waitFor("text:Spec2026");

    // Enable Swipe Back and swipe Left -> Right on Theme Settings to pop back to Settings
    await app.scroll("text:Monet Dynamic Color", 650);
    await app.waitFor("text:Enable Swipe Back");
    await app.press("text:Enable Swipe Back");
    await app.drag("id:subpage-container", { x: 520, y: 0 });
    await app.waitFor("id:subpage-container", { state: "gone" });
    await app.waitFor("text:Show FPS Monitor");

    // 3. About logo banner has NO hover overlay
    await app.scroll("text:Show FPS Monitor", 800);
    await app.waitFor("text:About");
    await app.press("text:About");
    await app.waitFor("id:about-logo-banner");
    expect(app.shows("id:about-logo-banner >> id:miuix-indication-hover")).toBe(false);
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 4. Three-state Navigation Badge + FloatingToolbar + Glass FAB placement
    await app.scroll("text:About", -800);
    await app.waitFor("text:Show Navigation Badge");
    await app.press("text:Show Navigation Badge");
    await app.waitFor("id:glass-rail-badge-icon");
    const expRail = app.layout("id:glass-navigation-rail")!;
    const expBadge = app.layout("id:glass-rail-badge-icon")!;
    // Expanded sidebar: badge overlays leading 28px icon top-right (near left edge, NOT far right of 250px rail)
    expect(expBadge.x - expRail.x).toBeLessThan(70);

    // Collapse to top capsule: badge moves inline immediately right of "Icon" label, vertically centered in 44px capsule
    await app.press("label:Toggle Sidebar");
    await app.waitFor("label:Show Sidebar");
    await app.wait(420);
    const colRail = app.layout("id:glass-navigation-rail")!;
    const colBadge = app.layout("id:glass-rail-badge-icon")!;
    const colCy = colRail.y + colRail.height * 0.5;
    const badgeCy = colBadge.y + colBadge.height * 0.5;
    expect(Math.abs(badgeCy - colCy)).toBeLessThanOrEqual(4.0);
    expect(colBadge.x).toBeGreaterThan(colRail.x + 80);

    // Restore expanded sidebar and test FloatingToolbar + FAB safe area
    await app.press("label:Show Sidebar");
    await app.waitFor("label:Toggle Sidebar");
    await app.wait(420);
    await app.scroll("text:Show Navigation Badge", 360);
    await app.waitFor("text:Show FloatingToolbar");
    await app.press("text:Show FloatingToolbar");
    await app.waitFor("id:floating-toolbar");
    const railNow = app.layout("id:glass-navigation-rail")!;
    const toolbarBox = app.layout("id:floating-toolbar")!;
    expect(toolbarBox.x).toBeGreaterThanOrEqual(railNow.x + railNow.width - 1);
    expect(toolbarBox.y).toBeGreaterThanOrEqual(52);

    await app.press("text:Show FloatingActionButton");
    await app.waitFor("id:floating-action-button");
    const fabBox = app.layout("id:floating-action-button")!;
    expect(fabBox.x).toBeGreaterThan(railNow.x + railNow.width);
    expect(fabBox.width).toBeGreaterThanOrEqual(52);
  }, 60_000);

  test("verifies Badge tight anchors, Star expansion & animated NavigateTest/NestedNav stacks, and popup scrollbar", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. Badge section: all 4 badges anchor tightly onto the upper-right quadrant of their 28x28 icons
    await app.scroll("text:SearchBar", 1250);
    await app.waitFor("id:home-badge-anchor-dot");
    for (const key of ["dot", "8", "99", "5"] as const) {
      const anchor = app.layout(`id:home-badge-anchor-${key}`)!;
      const badgeBox = app.layout(`id:home-badge-${key}`)!;
      expect(Math.abs(anchor.width - 28)).toBeLessThanOrEqual(1);
      expect(Math.abs(anchor.height - 28)).toBeLessThanOrEqual(1);
      // Left edge of every badge sits inside the right half of its 28x28 icon (zero detached float!)
      expect(badgeBox.x).toBeGreaterThanOrEqual(anchor.x + 13);
      expect(badgeBox.x).toBeLessThanOrEqual(anchor.x + anchor.width);
      expect(badgeBox.y).toBeGreaterThanOrEqual(anchor.y - 6);
      expect(badgeBox.y).toBeLessThanOrEqual(anchor.y + 8);
    }

    // 2. Navigate Test: 3 shape cards (Square, Circle, 5-Pointed Rounded Star) + real multi-depth Push/Pop stack
    await app.scroll("id:home-badge-anchor-dot", 950);
    await app.waitFor("text:Navigation test");
    await app.press("text:Navigation test");
    await app.waitFor("text:Navigate Test 1");
    await app.waitFor("id:nav-expansion-star-1");
    const starBox = app.layout("id:nav-expansion-star-1")!;
    expect(starBox.width).toBeGreaterThanOrEqual(100);
    expect(starBox.height).toBeGreaterThanOrEqual(100);
    expect(app.shows("id:card-star-svg")).toBe(true);

    // Click Star expansion card -> pushes Navigate Test 2 with Expansion transition
    await app.press("id:nav-expansion-star-1");
    await app.waitFor("text:Navigate Test 2");
    // Multi-push 3 pages at once -> Navigate Test 5
    await app.press("id:nav-test-layer-2 >> text:Push three pages at once");
    await app.waitFor("text:Navigate Test 5");
    // Single Back pops 5 -> 4
    await app.press("id:nav-test-layer-5 >> label:Back");
    await app.waitFor("text:Navigate Test 4");
    await app.waitFor("id:nav-test-layer-5", { state: "gone" });
    // Pop all returns straight to Home
    await app.press("id:nav-test-layer-4 >> text:Pop all Navigation pages");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 3. Nested Navigation: Inner stack animates Push Level 1 -> Level 1 / 2 and Pop back to Level 1
    await app.press("text:Nested Navigation Test");
    await app.waitFor("text:Nested Navigation");
    await app.waitFor("id:nested-inner-stack-card");
    await app.waitFor("text:Level 1");
    await app.press("id:nested-inner-layer-1 >> text:Push inner level");
    await app.waitFor("text:Level 1 / 2");
    await app.press("id:nested-inner-layer-2 >> text:Pop inner level");
    await app.waitFor("id:nested-inner-layer-2", { state: "gone" });
    await app.waitFor("text:Level 1");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });

    // 4. Preferences scrollable DropdownPref mounts dynamic Miuix popup scrollbar
    await app.press("id:glass-navigation-rail >> label:Preferences");
    await app.waitFor("text:DropdownPref (W)");
    await app.press("text:DropdownPref (W)");
    await app.waitFor("id:glass-popup-panel");
    const popupSb = app.layout("id:miuix-popup-scrollbar");
    expect(popupSb).not.toBeNull();
    expect(popupSb!.height).toBeGreaterThan(200);
    expect(app.layout("id:popup-scroll-indicator")).toBeNull();
    await app.keyboard.press("escape");
  }, 60_000);

  test("verifies draggable AVG/LOW FPS monitor, multi-depth About -> Licenses NavStack, and English <-> 简体中文 i18n", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    // 1. Default startup locale is strictly English
    expect(app.shows("id:glass-navigation-rail >> label:Home")).toBe(true);
    expect(app.shows("id:glass-navigation-rail >> label:Settings")).toBe(true);

    // Navigate to Settings
    await app.press("id:glass-navigation-rail >> label:Settings");
    await app.waitFor("text:Show FPS Monitor");

    // 2. Show FPS Monitor renders non-empty `AVG ... · LOW ...` capsule and supports free dragging
    await app.press("text:Show FPS Monitor");
    await app.waitFor("id:fps-monitor-capsule");
    await app.waitFor("text:/AVG \\d+ · LOW \\d+/");
    const fpsBefore = app.layout("id:fps-monitor-capsule")!;
    expect(fpsBefore.width).toBeGreaterThan(80);
    expect(fpsBefore.height).toBeGreaterThan(18);
    await app.drag("id:fps-monitor-capsule", { x: 140, y: 110 });
    const fpsAfter = app.layout("id:fps-monitor-capsule")!;
    expect(fpsAfter.x - fpsBefore.x).toBeGreaterThan(60);
    expect(fpsAfter.y - fpsBefore.y).toBeGreaterThan(50);
    await app.press("text:Show FPS Monitor");
    await app.waitFor("id:fps-monitor-capsule", { state: "gone" });

    // 3. Multi-depth `About -> Third Party Licenses` mounts stacked NavStack layers (depth 0 + depth 1)
    await app.press("text:About");
    await app.waitFor("id:subpage-layer-0");
    await app.waitFor("text:Third Party Licenses");
    await app.press("text:Third Party Licenses");
    await app.waitFor("id:subpage-layer-1");
    await app.waitFor("text:compose-miuix-ui/miuix");
    // Depth-0 About layer stays alive underneath depth-1 License layer (true multi-depth NavStack!)
    expect(app.layout("id:subpage-layer-0")).not.toBeNull();
    expect(app.layout("id:subpage-layer-1")).not.toBeNull();
    await app.press("label:Back");
    await app.waitFor("id:subpage-layer-1", { state: "gone" });
    await app.waitFor("text:Miuix for NSH");
    await app.press("label:Back");
    await app.waitFor("id:subpage-layer-0", { state: "gone" });

    // 4. Theme Settings: Enable Gesture Scroll + bottom Language selector (English <-> 简体中文)
    await app.press("text:Theme Settings");
    await app.waitFor("text:Enable Swipe Back");
    await app.scroll("text:Enable Swipe Back", 600);
    await app.waitFor("text:Enable Gesture Scroll");
    await app.waitFor("text:Language");
    await app.press("text:Language");
    await app.waitFor("text:简体中文");
    await app.press("text:简体中文");

    // Immediate live Chinese UI update (sidebar + Theme Settings page)
    await app.waitFor("text:主题设置");
    await app.waitFor("text:手势滚动");
    await app.waitFor("text:语言");
    expect(app.shows("id:glass-navigation-rail >> label:首页")).toBe(true);
    expect(app.shows("id:glass-navigation-rail >> label:图标")).toBe(true);
    expect(app.shows("id:glass-navigation-rail >> label:颜色")).toBe(true);
    expect(app.shows("id:glass-navigation-rail >> label:字体样式")).toBe(true);
    expect(app.shows("id:glass-navigation-rail >> label:设置")).toBe(true);

    // Medium 1000x800 top capsule allocates generous CJK slot widths without clipping
    await app.setViewport(1000, 800);
    await app.waitFor("label:Show Sidebar");
    const cjkCapsule = app.layout("id:glass-navigation-rail")!;
    expect(cjkCapsule.height).toBeLessThanOrEqual(48);
    expect(cjkCapsule.width).toBeGreaterThanOrEqual(340);
    await app.setViewport(1280, 800);
    await app.waitFor("label:Toggle Sidebar");

    // Switch back to English -> immediate restore
    await app.press("text:语言");
    await app.waitFor("text:English");
    await app.press("text:English");
    await app.waitFor("text:Theme Settings");
    await app.waitFor("text:Enable Gesture Scroll");
    expect(app.shows("id:glass-navigation-rail >> label:Home")).toBe(true);
    expect(app.shows("id:glass-navigation-rail >> label:Settings")).toBe(true);

    // 5. Android system Back unwinds subpage -> Settings tab -> Home tab, then releases at Home
    await app.back();
    await app.waitFor("id:subpage-layer-0", { state: "gone" });
    await app.back();
    await app.waitFor("text:Basic Component");
    let homeBackRejected = false;
    try {
      await app.back();
    } catch {
      homeBackRejected = true;
    }
    expect(homeBackRejected).toBe(true);
  }, 60_000);
});
