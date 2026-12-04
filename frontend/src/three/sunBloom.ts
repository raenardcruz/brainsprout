import * as THREE from "three";
import { EffectComposer } from "three/examples/jsm/postprocessing/EffectComposer.js";
import { OutputPass } from "three/examples/jsm/postprocessing/OutputPass.js";
import { RenderPass } from "three/examples/jsm/postprocessing/RenderPass.js";
import { ShaderPass } from "three/examples/jsm/postprocessing/ShaderPass.js";
import { UnrealBloomPass } from "three/examples/jsm/postprocessing/UnrealBloomPass.js";
import { QUALITY } from "./quality";
import type { WaterBiomeKey } from "./waterShaders";

export interface SunBloomController {
  render: () => void;
  setSize: (width: number, height: number) => void;
  setPixelRatio: (pixelRatio: number) => void;
  setBiome: (biome: WaterBiomeKey) => void;
  dispose: () => void;
}

interface SunBloomPreset {
  bloomStrength: number;
  bloomRadius: number;
  bloomThreshold: number;
  bloomTints: readonly [number, number, number][];
  washColor: number;
  washStrength: number;
  ambientWarmth: number;
  cssInner: string;
  cssMid: string;
}

const WARM_GOLD_TINTS: readonly [number, number, number][] = [
  [1.0, 0.97, 0.90],
  [1.0, 0.93, 0.78],
  [1.0, 0.88, 0.66],
  [1.0, 0.83, 0.56],
  [1.0, 0.78, 0.48],
];

const ALPINE_GOLD_TINTS: readonly [number, number, number][] = [
  [1.0, 0.98, 0.93],
  [1.0, 0.96, 0.87],
  [1.0, 0.94, 0.81],
  [1.0, 0.92, 0.77],
  [1.0, 0.90, 0.74],
];

const SUN_BLOOM_BIOMES: Record<WaterBiomeKey, SunBloomPreset> = {
  archipelago: {
    bloomStrength: 0.24,
    bloomRadius: 0.72,
    bloomThreshold: 0.86,
    bloomTints: WARM_GOLD_TINTS,
    washColor: 0xffdc96,
    washStrength: 0.16,
    ambientWarmth: 0.045,
    cssInner: "rgba(255, 224, 152, 0.30)",
    cssMid: "rgba(255, 194, 108, 0.13)",
  },
  meadow: {
    bloomStrength: 0.25,
    bloomRadius: 0.75,
    bloomThreshold: 0.85,
    bloomTints: WARM_GOLD_TINTS,
    washColor: 0xffde98,
    washStrength: 0.18,
    ambientWarmth: 0.05,
    cssInner: "rgba(255, 226, 154, 0.32)",
    cssMid: "rgba(255, 198, 112, 0.14)",
  },
  tropical: {
    bloomStrength: 0.28,
    bloomRadius: 0.78,
    bloomThreshold: 0.84,
    bloomTints: WARM_GOLD_TINTS,
    washColor: 0xffe39e,
    washStrength: 0.20,
    ambientWarmth: 0.055,
    cssInner: "rgba(255, 232, 162, 0.34)",
    cssMid: "rgba(255, 206, 118, 0.15)",
  },
  autumn: {
    bloomStrength: 0.30,
    bloomRadius: 0.80,
    bloomThreshold: 0.82,
    bloomTints: WARM_GOLD_TINTS,
    washColor: 0xffc472,
    washStrength: 0.22,
    ambientWarmth: 0.065,
    cssInner: "rgba(255, 196, 112, 0.36)",
    cssMid: "rgba(255, 156, 78, 0.16)",
  },
  alpine: {
    bloomStrength: 0.22,
    bloomRadius: 0.65,
    bloomThreshold: 0.90,
    bloomTints: ALPINE_GOLD_TINTS,
    washColor: 0xfff0d0,
    washStrength: 0.13,
    ambientWarmth: 0.025,
    cssInner: "rgba(255, 240, 204, 0.24)",
    cssMid: "rgba(255, 222, 168, 0.10)",
  },
};

// Matches the primary sun direction in sceneUtils.ts and waterShaders.ts
const SUN_DIR = new THREE.Vector3(16, 17, 13).normalize();

const WarmSunAmbientShader = {
  uniforms: {
    tDiffuse: { value: null as THREE.Texture | null },
    uSunUv: { value: new THREE.Vector2(0.75, 0.92) },
    uAlignment: { value: 0.85 },
    uAspect: { value: 1.0 },
    uSunColor: { value: new THREE.Color(0xffdc96) },
    uWashStrength: { value: 0.16 },
    uAmbientWarmth: { value: 0.045 },
  },
  vertexShader: /* glsl */ `
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
    }
  `,
  fragmentShader: /* glsl */ `
    uniform sampler2D tDiffuse;
    uniform vec2 uSunUv;
    uniform float uAlignment;
    uniform float uAspect;
    uniform vec3 uSunColor;
    uniform float uWashStrength;
    uniform float uAmbientWarmth;
    varying vec2 vUv;

    void main() {
      vec4 texel = texture2D(tDiffuse, vUv);
      vec3 col = texel.rgb;

      vec2 delta = (vUv - uSunUv) * vec2(uAspect, 1.0);
      float d = length(delta);

      float corona = (exp(-d * 1.45) * 0.65 + exp(-d * 3.3) * 0.35) * uAlignment;
      float topVeil = smoothstep(0.2, 1.0, vUv.y) * (0.28 + 0.32 * uAlignment);
      float glow = (corona * 0.85 + topVeil * 0.25) * uWashStrength;

      // Soft screen-like linear blend so highlights stay luminous without harsh clipping
      col += uSunColor * glow * (1.0 - min(col, vec3(0.85)) * 0.45);

      float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
      float warmMask = smoothstep(0.18, 0.95, luma);
      vec3 warmScale = vec3(
        1.0 + uAmbientWarmth,
        1.0 + uAmbientWarmth * 0.42,
        1.0 - uAmbientWarmth * 0.35
      );
      col *= mix(vec3(1.0), warmScale, warmMask);

      gl_FragColor = vec4(col, texel.a);
    }
  `,
};

const _camRight = new THREE.Vector3();
const _camUp = new THREE.Vector3();
const _camBack = new THREE.Vector3();
const _sunScreenAnchor = { u: 0.75, v: 0.92, alignment: 0.85 };

function computeSunScreenAnchor(camera: THREE.Camera): typeof _sunScreenAnchor {
  camera.updateMatrixWorld();
  camera.matrixWorld.extractBasis(_camRight, _camUp, _camBack);

  const sx = SUN_DIR.dot(_camRight);
  const sy = SUN_DIR.dot(_camUp);
  const sz = -SUN_DIR.dot(_camBack);

  _sunScreenAnchor.u = THREE.MathUtils.clamp(0.5 + sx * 0.65, -0.15, 1.15);
  _sunScreenAnchor.v = THREE.MathUtils.clamp(0.84 + sy * 0.24, 0.72, 1.06);
  const facing = THREE.MathUtils.smoothstep(sz, -0.85, 0.75);
  _sunScreenAnchor.alignment = 0.45 + 0.55 * facing;
  return _sunScreenAnchor;
}

function applyBloomTints(
  bloomPass: UnrealBloomPass,
  tints: readonly [number, number, number][],
): void {
  for (let i = 0; i < bloomPass.bloomTintColors.length; i++) {
    const rgb = tints[i] ?? tints[tints.length - 1];
    bloomPass.bloomTintColors[i].set(rgb[0], rgb[1], rgb[2]);
  }
}

/**
 * Creates a two-tier warm sun ambient bloom pipeline:
 * - Desktop (`QUALITY.bloomEnabled`): HDR `EffectComposer` with warm `UnrealBloomPass`,
 *   directional warm sun-wash shader, and `OutputPass`.
 * - Mobile/low-power: direct `renderer.render()` paired with a compositor-only
 *   camera-relative radial sun glow overlay to avoid extra GPU render-target passes.
 */
export function createSunBloomPipeline(
  renderer: THREE.WebGLRenderer,
  scene: THREE.Scene,
  camera: THREE.Camera,
  host: HTMLElement,
  initialBiome: WaterBiomeKey = "archipelago",
): SunBloomController {
  if (QUALITY.bloomEnabled) {
    return createPostProcessingPipeline(renderer, scene, camera, host, initialBiome);
  }
  return createLightweightOverlayPipeline(renderer, scene, camera, host, initialBiome);
}

function createPostProcessingPipeline(
  renderer: THREE.WebGLRenderer,
  scene: THREE.Scene,
  camera: THREE.Camera,
  host: HTMLElement,
  initialBiome: WaterBiomeKey,
): SunBloomController {
  const w = Math.max(1, host.clientWidth);
  const h = Math.max(1, host.clientHeight);
  const preset = SUN_BLOOM_BIOMES[initialBiome];

  const renderTarget = new THREE.WebGLRenderTarget(w, h, {
    type: THREE.HalfFloatType,
    samples: QUALITY.antialias && renderer.capabilities.isWebGL2 ? 4 : 0,
  });
  renderTarget.texture.name = "SunBloom.rt";

  const composer = new EffectComposer(renderer, renderTarget);
  composer.setPixelRatio(renderer.getPixelRatio());
  composer.setSize(w, h);

  const renderPass = new RenderPass(scene, camera);
  const bloomPass = new UnrealBloomPass(
    new THREE.Vector2(w, h),
    preset.bloomStrength,
    preset.bloomRadius,
    preset.bloomThreshold,
  );
  applyBloomTints(bloomPass, preset.bloomTints);

  const sunPass = new ShaderPass(WarmSunAmbientShader);
  sunPass.uniforms.uAspect.value = w / h;
  sunPass.uniforms.uSunColor.value.setHex(preset.washColor);
  sunPass.uniforms.uWashStrength.value = preset.washStrength;
  sunPass.uniforms.uAmbientWarmth.value = preset.ambientWarmth;

  const outputPass = new OutputPass();

  composer.addPass(renderPass);
  composer.addPass(bloomPass);
  composer.addPass(sunPass);
  composer.addPass(outputPass);

  const applyPreset = (biome: WaterBiomeKey): void => {
    const next = SUN_BLOOM_BIOMES[biome];
    bloomPass.strength = next.bloomStrength;
    bloomPass.radius = next.bloomRadius;
    bloomPass.threshold = next.bloomThreshold;
    applyBloomTints(bloomPass, next.bloomTints);
    sunPass.uniforms.uSunColor.value.setHex(next.washColor);
    sunPass.uniforms.uWashStrength.value = next.washStrength;
    sunPass.uniforms.uAmbientWarmth.value = next.ambientWarmth;
  };

  return {
    render() {
      const anchor = computeSunScreenAnchor(camera);
      (sunPass.uniforms.uSunUv.value as THREE.Vector2).set(anchor.u, anchor.v);
      sunPass.uniforms.uAlignment.value = anchor.alignment;
      composer.render();
    },
    setSize(width: number, height: number) {
      const safeW = Math.max(1, width);
      const safeH = Math.max(1, height);
      composer.setSize(safeW, safeH);
      sunPass.uniforms.uAspect.value = safeW / safeH;
    },
    setPixelRatio(pixelRatio: number) {
      composer.setPixelRatio(pixelRatio);
    },
    setBiome(biome: WaterBiomeKey) {
      applyPreset(biome);
    },
    dispose() {
      bloomPass.dispose();
      sunPass.dispose();
      outputPass.dispose();
      renderPass.dispose();
      composer.renderTarget1.dispose();
      composer.renderTarget2.dispose();
      composer.dispose();
    },
  };
}

function createLightweightOverlayPipeline(
  renderer: THREE.WebGLRenderer,
  scene: THREE.Scene,
  camera: THREE.Camera,
  host: HTMLElement,
  initialBiome: WaterBiomeKey,
): SunBloomController {
  const wrapper = document.createElement("div");
  wrapper.setAttribute("aria-hidden", "true");
  wrapper.style.position = "absolute";
  wrapper.style.inset = "0";
  wrapper.style.overflow = "hidden";
  wrapper.style.pointerEvents = "none";
  wrapper.style.zIndex = "1";

  const orb = document.createElement("div");
  orb.style.position = "absolute";
  orb.style.left = "-25%";
  orb.style.top = "-25%";
  orb.style.width = "150%";
  orb.style.height = "150%";
  orb.style.mixBlendMode = "screen";
  orb.style.willChange = "transform, opacity";
  orb.style.pointerEvents = "none";

  wrapper.appendChild(orb);
  host.appendChild(wrapper);

  const applyGradient = (biome: WaterBiomeKey): void => {
    const preset = SUN_BLOOM_BIOMES[biome];
    orb.style.background =
      `radial-gradient(ellipse 68% 58% at 50% 50%, ` +
      `${preset.cssInner} 0%, ` +
      `${preset.cssMid} 38%, ` +
      `rgba(255, 210, 130, 0) 74%)`;
  };
  applyGradient(initialBiome);

  let lastU = NaN;
  let lastV = NaN;
  let lastAlignment = NaN;

  return {
    render() {
      renderer.render(scene, camera);

      const anchor = computeSunScreenAnchor(camera);
      if (
        Math.abs(anchor.u - lastU) > 0.004 ||
        Math.abs(anchor.v - lastV) > 0.004 ||
        Math.abs(anchor.alignment - lastAlignment) > 0.004
      ) {
        lastU = anchor.u;
        lastV = anchor.v;
        lastAlignment = anchor.alignment;
        const offsetX = (anchor.u - 0.5) * 66.67;
        const offsetY = (0.5 - anchor.v) * 66.67;
        orb.style.transform = `translate3d(${offsetX.toFixed(2)}%, ${offsetY.toFixed(2)}%, 0)`;
        orb.style.opacity = (0.55 + 0.45 * anchor.alignment).toFixed(3);
      }
    },
    setSize() {
      // CSS overlay tracks host bounds automatically.
    },
    setPixelRatio() {
      // Direct renderer pixel ratio is already updated by createAdaptiveResolution.
    },
    setBiome(biome: WaterBiomeKey) {
      applyGradient(biome);
    },
    dispose() {
      wrapper.remove();
    },
  };
}
