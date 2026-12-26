import { describe, expect, open, test } from "nsh/test";

describe("nsh-miuix official OS4 gallery", () => {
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
    // Depth-0 About layer enters `.hidden()` dormancy while fully covered by depth-1 License layer,
    // then immediately restores alive with preserved state upon popping depth-1!
    expect(app.layout("id:subpage-layer-0")).toBeNull();
    expect(app.layout("id:subpage-layer-1")).not.toBeNull();
    await app.press("label:Back");
    await app.waitFor("id:subpage-layer-1", { state: "gone" });
    expect(app.layout("id:subpage-layer-0")).not.toBeNull();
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
    await app.waitFor("text:Miuix Demo");
    await app.press("label:Back");
    await app.waitFor("id:subpage-container", { state: "gone" });
  }, 60_000);
});
