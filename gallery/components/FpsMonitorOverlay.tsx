import { computed, effect, safeArea, signal, Text, View } from "nsh";
import type { GalleryState } from "../state/AppState";

const CAPSULE_W_FALLBACK = 152;
const CAPSULE_H_FALLBACK = 28;
const SAFE_MARGIN = 10;

function fpsHealthColor(fps: number): string {
  if (fps >= 55) return "#18a058";
  if (fps >= 35) return "#f59e0b";
  return "#e94634";
}

/**
 * Draggable real-time VSync FPS monitor capsule (`FPSMonitor.kt:48-180`):
 * samples frame deltas via `requestAnimationFrame` ONLY while mounted, computes
 * rolling `AVG` and slowest `1% LOW` FPS every ~320ms, colors metrics by health,
 * and allows free mouse/touch dragging clamped within the window safe area.
 */
export function FpsMonitorOverlay(props: { state: GalleryState }) {
  const { state } = props;
  const avgFps = signal(60);
  const low1Fps = signal(60);

  const capsuleW = signal(CAPSULE_W_FALLBACK);
  const capsuleH = signal(CAPSULE_H_FALLBACK);
  const initSafe = safeArea();
  const posX = signal(
    Math.max(
      SAFE_MARGIN + initSafe.left,
      Math.round((state.viewportWidth() - CAPSULE_W_FALLBACK) / 2),
    ),
  );
  // Place below the 56px TopAppBar / Stage-2 top glass capsule + status-bar safe area.
  const posY = signal(62 + initSafe.top);

  // Keep capsule clamped inside the window safe area whenever viewport or safeArea changes.
  effect(() => {
    const sa = safeArea();
    const minX = SAFE_MARGIN + sa.left;
    const minY = SAFE_MARGIN + sa.top;
    const maxX = Math.max(minX, state.viewportWidth() - capsuleW() - SAFE_MARGIN - sa.right);
    const maxY = Math.max(minY, state.viewportHeight() - capsuleH() - SAFE_MARGIN - sa.bottom);
    const cx = posX();
    const cy = posY();
    if (cx < minX || cx > maxX) {
      posX.set(Math.max(minX, Math.min(maxX, cx)));
    }
    if (cy < minY || cy > maxY) {
      posY.set(Math.max(minY, Math.min(maxY, cy)));
    }
  });

  // Lightweight VSync frame-delta sampler (120-frame rolling window, ~320ms UI flush).
  // Completely torn down on unmount when `showFPSMonitor` turns OFF (0 background ticks).
  effect(() => {
    let alive = true;
    let rafId: number | undefined;
    let lastTs = 0;
    let lastFlushTs = 0;
    const deltas: number[] = [];

    const step = (ts: number) => {
      if (!alive) return;
      if (lastTs > 0) {
        const dt = ts - lastTs;
        if (dt >= 0.5 && dt <= 250) {
          deltas.push(dt);
          if (deltas.length > 120) {
            deltas.shift();
          }
        }
      } else {
        lastFlushTs = ts;
      }
      lastTs = ts;

      if (deltas.length >= 4 && ts - lastFlushTs >= 320) {
        lastFlushTs = ts;
        let sum = 0;
        for (let i = 0; i < deltas.length; i++) {
          sum += deltas[i];
        }
        const meanDt = sum / deltas.length;
        const avg = Math.max(1, Math.min(240, Math.round(1000 / Math.max(1, meanDt))));

        // Exact `FPSMonitor.kt:108-135`: slowest 1% frames determine `LOW` FPS.
        const sorted = deltas.slice().sort((a, b) => b - a);
        const slowCount = Math.max(1, Math.ceil(sorted.length * 0.01));
        let slowSum = 0;
        for (let i = 0; i < slowCount; i++) {
          slowSum += sorted[i];
        }
        const low = Math.max(
          1,
          Math.min(avg, Math.round(1000 / Math.max(1, slowSum / slowCount))),
        );
        avgFps.set(avg);
        low1Fps.set(low);
      }

      rafId = requestAnimationFrame(step);
    };

    rafId = requestAnimationFrame(step);
    return () => {
      alive = false;
      if (rafId !== undefined) {
        cancelAnimationFrame(rafId);
      }
    };
  });

  let dragStartX = 0;
  let dragStartY = 0;
  let pointerStartX = 0;
  let pointerStartY = 0;

  const isDark = computed(() => state.resolvedDark());
  const labelColor = computed(() => (isDark() ? "#d1d1d6" : "#3c3c43"));
  const capsuleStyle = computed(() => ({
    position: "absolute" as const,
    left: posX(),
    top: posY(),
    pointerEvents: "auto" as const,
    backgroundColor: isDark() ? "rgba(38, 38, 44, 0.84)" : "rgba(240, 240, 245, 0.82)",
    borderColor: isDark() ? "rgba(255, 255, 255, 0.14)" : "rgba(0, 0, 0, 0.10)",
    borderWidth: 1,
    borderRadius: 999,
    backdropFilter: "blur(20px)",
    boxShadow: "0 4px 12px rgba(0, 0, 0, 0.16)",
  }));

  return (
    <View
      testID="fps-monitor-overlay"
      class="absolute inset-0"
      style={{ pointerEvents: "box-none" }}
    >
      <View
        testID="fps-monitor-capsule"
        class="flex-row items-center gap-[6px] px-[12px] py-[5px]"
        style={capsuleStyle()}
        accessibilityLabel={`AVG ${avgFps()} · LOW ${low1Fps()}`}
        onLayout={(e) => {
          if (e.bounds.size.width > 10) capsuleW.set(e.bounds.size.width);
          if (e.bounds.size.height > 10) capsuleH.set(e.bounds.size.height);
        }}
        onStartShouldSetResponder={() => true}
        onMoveShouldSetResponder={() => true}
        onResponderTerminationRequest={() => false}
        onResponderGrant={(e) => {
          dragStartX = posX();
          dragStartY = posY();
          pointerStartX = e.pageX;
          pointerStartY = e.pageY;
          return true;
        }}
        onResponderMove={(e) => {
          const sa = safeArea();
          const minX = SAFE_MARGIN + sa.left;
          const minY = SAFE_MARGIN + sa.top;
          const maxX = Math.max(minX, state.viewportWidth() - capsuleW() - SAFE_MARGIN - sa.right);
          const maxY = Math.max(minY, state.viewportHeight() - capsuleH() - SAFE_MARGIN - sa.bottom);
          const nextX = Math.max(
            minX,
            Math.min(maxX, Math.round(dragStartX + (e.pageX - pointerStartX))),
          );
          const nextY = Math.max(
            minY,
            Math.min(maxY, Math.round(dragStartY + (e.pageY - pointerStartY))),
          );
          posX.set(nextX);
          posY.set(nextY);
        }}
      >
        <Text
          testID="fps-monitor-text"
          class="text-[12px] font-semibold tabular-nums"
          style={{ color: labelColor() }}
        >
          <Text style={{ color: labelColor() }}>AVG </Text>
          <Text style={{ color: fpsHealthColor(avgFps()) }}>{String(avgFps())}</Text>
          <Text style={{ color: labelColor() }}> · LOW </Text>
          <Text style={{ color: fpsHealthColor(low1Fps()) }}>{String(low1Fps())}</Text>
        </Text>
      </View>
    </View>
  );
}
