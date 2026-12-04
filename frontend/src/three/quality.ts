import * as THREE from "three";

const ua = typeof navigator !== "undefined" ? navigator.userAgent : "";
const coarse =
  typeof window !== "undefined" && !!window.matchMedia?.("(pointer: coarse)").matches;
const small =
  typeof window !== "undefined" && Math.min(window.screen.width, window.screen.height) <= 820;
const cores = typeof navigator !== "undefined" ? (navigator.hardwareConcurrency ?? 8) : 8;

export const IS_LOW_POWER =
  /Android|iPhone|iPad|iPod|Mobile/i.test(ua) || (coarse && small) || cores <= 4;

export const QUALITY = {
  lowPower: IS_LOW_POWER,
  maxPixelRatio: IS_LOW_POWER ? 1.5 : 2,
  minPixelRatio: 1,
  antialias: !IS_LOW_POWER,
  shadowMapSize: IS_LOW_POWER ? 1024 : 2048,
  shadowType: IS_LOW_POWER ? THREE.PCFShadowMap : THREE.PCFSoftShadowMap,
  shadowUpdateInterval: IS_LOW_POWER ? 3 : 1,
  oceanSegments: IS_LOW_POWER ? 80 : 168,
  depthPassScale: IS_LOW_POWER ? 0.5 : 1,
  anisotropy: IS_LOW_POWER ? 2 : 8,
  lowShaderQuality: IS_LOW_POWER,
  fogSphereWidthSegments: IS_LOW_POWER ? 16 : 32,
  fogSphereHeightSegments: IS_LOW_POWER ? 12 : 24,
  maxModelTextureSize: IS_LOW_POWER ? 128 : 0,
  maxTerrainTextureSize: IS_LOW_POWER ? 256 : 0,
  maxCustomModelTextureSize: IS_LOW_POWER ? 256 : 0,
  maxConcurrentGltfLoads: IS_LOW_POWER ? 3 : 8,
  bloomEnabled: !IS_LOW_POWER,
} as const;

export function initialPixelRatio(): number {
  return Math.min(window.devicePixelRatio || 1, QUALITY.maxPixelRatio);
}

interface ResizableImageLike {
  width?: number;
  height?: number;
  close?: () => void;
}

export async function downscaleTextureInPlace(tex: THREE.Texture, maxDim: number): Promise<void> {
  tex.anisotropy = QUALITY.anisotropy;
  if (maxDim <= 0) return;

  const img = tex.source?.data as ResizableImageLike | undefined;
  if (!img || typeof img.width !== "number" || typeof img.height !== "number") return;
  if (img.width <= maxDim && img.height <= maxDim) return;

  const scale = maxDim / Math.max(img.width, img.height);
  const targetW = Math.max(1, Math.round(img.width * scale));
  const targetH = Math.max(1, Math.round(img.height * scale));

  let resized: ImageBitmap | HTMLCanvasElement | null = null;
  if (typeof createImageBitmap === "function") {
    try {
      resized = await createImageBitmap(img as ImageBitmapSource, {
        resizeWidth: targetW,
        resizeHeight: targetH,
        resizeQuality: "medium",
        colorSpaceConversion: "none",
        premultiplyAlpha: "none",
      } as ImageBitmapOptions);
    } catch {
      resized = null;
    }
  }

  if (!resized && typeof document !== "undefined") {
    const canvas = document.createElement("canvas");
    canvas.width = targetW;
    canvas.height = targetH;
    const ctx = canvas.getContext("2d");
    if (ctx) {
      try {
        ctx.drawImage(img as CanvasImageSource, 0, 0, targetW, targetH);
        resized = canvas;
      } catch {
        resized = null;
      }
    }
  }

  if (resized) {
    tex.source.data = resized;
    img.close?.();
  }
}

export function disposeDiscardedTexture(tex: THREE.Texture): void {
  (tex.source?.data as ResizableImageLike | undefined)?.close?.();
  tex.dispose();
}

/**
 * Downscales WebGL pixel ratio in 0.25 steps when sustained frame times exceed 24 ms.
 */
export function createAdaptiveResolution(
  renderer: THREE.WebGLRenderer,
  onPixelRatioChange?: (pixelRatio: number) => void,
): {
  tick: (now: number) => void;
  reset: () => void;
} {
  let last = 0;
  let samples = 0;
  let total = 0;

  return {
    tick(now: number) {
      if (last > 0) {
        const dt = now - last;
        if (dt > 0 && dt <= 100) {
          total += dt;
          samples++;
          if (samples >= 90) {
            const avg = total / samples;
            samples = 0;
            total = 0;
            const current = renderer.getPixelRatio();
            if (avg > 24 && current > QUALITY.minPixelRatio) {
              const next = Math.max(QUALITY.minPixelRatio, current - 0.25);
              if (next !== current) {
                renderer.setPixelRatio(next);
                onPixelRatioChange?.(next);
              }
            }
          }
        }
      }
      last = now;
    },
    reset() {
      last = 0;
      samples = 0;
      total = 0;
    },
  };
}

/**
 * Caches animated scene objects and terrain shader uniforms to avoid per-frame scene graph traversals.
 */
export class AnimatedObjectRegistry {
  public readonly locks: THREE.Object3D[] = [];
  public readonly rings: THREE.Object3D[] = [];
  public readonly rotors: THREE.Object3D[] = [];
  public readonly boats: THREE.Object3D[] = [];
  public readonly floes: THREE.Object3D[] = [];
  public readonly uniforms: { uTime: { value: number } }[] = [];
  private nextScanAt = 0;

  public invalidate(): void {
    this.nextScanAt = 0;
  }

  public refresh(root: THREE.Object3D | null | undefined, elapsed: number): void {
    if (!root || elapsed < this.nextScanAt) return;
    this.nextScanAt = elapsed + 0.5;
    this.locks.length = 0;
    this.rings.length = 0;
    this.rotors.length = 0;
    this.boats.length = 0;
    this.floes.length = 0;
    this.uniforms.length = 0;

    root.traverse((obj) => {
      if (obj.userData.isFloatingLockBadge) {
        this.locks.push(obj);
      }
      if (obj.userData.isActiveRing) {
        this.rings.push(obj);
      }
      if (obj.userData.isMillRotor) {
        this.rotors.push(obj);
      }
      if (obj.userData.isDockedBoat) {
        this.boats.push(obj);
      }
      if (obj.userData.isIceFloe) {
        this.floes.push(obj);
      }
      const list = obj.userData.shaderUniforms as { uTime: { value: number } }[] | undefined;
      if (Array.isArray(list)) {
        for (const u of list) {
          this.uniforms.push(u);
        }
      }
    });
  }

  public setTime(elapsed: number): void {
    for (const u of this.uniforms) {
      u.uTime.value = elapsed;
    }
  }
}
