import { describe, expect, open, test } from "nsh/test";
import { Icons } from "nsh-miuix";

describe("nsh-miuix official OS4 gallery", () => {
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
    expect(Icons.names().length).toBe(920);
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
    await app.waitFor("text:TextFieldPreference");
    await app.waitFor("text:Value: Miuix");
    await app.waitFor("text:DropdownPref (W)");
    await app.press("text:DropdownPref (W)");
    await app.waitFor("id:glass-popup-panel");
    const popupSb = app.layout("id:miuix-popup-scrollbar");
    expect(popupSb).not.toBeNull();
    expect(popupSb!.height).toBeGreaterThan(200);
    expect(app.layout("id:popup-scroll-indicator")).toBeNull();
    await app.keyboard.press("escape");
  }, 60_000);

  test("verifies v0.9.5-rc07 GlassActionBar action click and TopAppBar alternate navigation button", async () => {
    const app = await open("./App.tsx", { width: 1280, height: 800, platform: "windows" });
    await app.waitFor("id:glass-navigation-rail");

    await app.waitFor("text:Glass Component");
    await app.press("text:Glass Component");
    await app.waitFor("text:Popup");
    await app.scroll("text:Popup", 500);
    await app.waitFor("text:Toggle TopAppBar Button");
    await app.press("text:Toggle TopAppBar Button");
    await app.waitFor("label:Close action mode");
    await app.press("label:Close action mode");
    await app.waitFor("label:Close action mode", { state: "gone" });

    await app.waitFor("text:ActionBar");
    await app.press("text:ActionBar");
    await app.waitFor("id:glass-action-bar");
    await app.wait(220);
    await app.press("id:glass-action-bar >> text:Share");
    await app.waitFor("text:Last action: Share");
  }, 60_000);
});
