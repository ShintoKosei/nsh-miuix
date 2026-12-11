import { describe, expect, open, test } from "nsh/test";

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
});
