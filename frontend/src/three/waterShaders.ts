import * as THREE from "three";
import type { BiomeType } from "../types";
import { QUALITY } from "./quality";

export type WaterBiomeKey = BiomeType | "archipelago";

export interface WaterBiomePalette {
  shallowColor: THREE.Color;
  midColor: THREE.Color;
  deepColor: THREE.Color;
  foamColor: THREE.Color;
  causticColor: THREE.Color;
  skyHorizonColor: THREE.Color;
  fogColor: THREE.Color;
  fogDensity: number;
  sandDryColor: THREE.Color;
  sandWetColor: THREE.Color;
  seabedDeepColor: THREE.Color;
  depthDensity: number;
  causticMaxDepth: number;
  foamWidth: number;
  waveScale: number;
  isSand: boolean;
}

function linearColor(hex: number): THREE.Color {
  return new THREE.Color(hex);
}

export const WATER_BIOME_PALETTES: Record<WaterBiomeKey, WaterBiomePalette> = {
  meadow: {
    shallowColor: linearColor(0x55e6df),
    midColor: linearColor(0x1daed4),
    deepColor: linearColor(0x0b5f8e),
    foamColor: linearColor(0xf4feff),
    causticColor: linearColor(0xa6fff6),
    skyHorizonColor: linearColor(0x9be7fb),
    fogColor: linearColor(0x36c2de),
    fogDensity: 0.0085,
    sandDryColor: linearColor(0xf5dea6),
    sandWetColor: linearColor(0xc59f5c),
    seabedDeepColor: linearColor(0x47888d),
    depthDensity: 1.45,
    causticMaxDepth: 1.75,
    foamWidth: 0.34,
    waveScale: 0.92,
    isSand: true,
  },
  autumn: {
    shallowColor: linearColor(0x4ad1cf),
    midColor: linearColor(0x188eb3),
    deepColor: linearColor(0x0b4870),
    foamColor: linearColor(0xf5fcff),
    causticColor: linearColor(0x96f3ee),
    skyHorizonColor: linearColor(0xa4dfef),
    fogColor: linearColor(0x2da8c4),
    fogDensity: 0.0088,
    sandDryColor: linearColor(0xeeca90),
    sandWetColor: linearColor(0xb6864c),
    seabedDeepColor: linearColor(0x3f757a),
    depthDensity: 1.6,
    causticMaxDepth: 1.55,
    foamWidth: 0.36,
    waveScale: 1.05,
    isSand: true,
  },
  tropical: {
    shallowColor: linearColor(0x6af5e6),
    midColor: linearColor(0x1bc4dc),
    deepColor: linearColor(0x0a6c9e),
    foamColor: linearColor(0xf9ffff),
    causticColor: linearColor(0xc7fff9),
    skyHorizonColor: linearColor(0xa8f1ff),
    fogColor: linearColor(0x39cbe6),
    fogDensity: 0.0078,
    sandDryColor: linearColor(0xfce8b6),
    sandWetColor: linearColor(0xd1ab6a),
    seabedDeepColor: linearColor(0x5da7a4),
    depthDensity: 1.18,
    causticMaxDepth: 2.1,
    foamWidth: 0.38,
    waveScale: 0.88,
    isSand: true,
  },
  alpine: {
    shallowColor: linearColor(0x6bd4ec),
    midColor: linearColor(0x2484b5),
    deepColor: linearColor(0x0f3b66),
    foamColor: linearColor(0xf2fbff),
    causticColor: linearColor(0xb8efff),
    skyHorizonColor: linearColor(0xbde7f7),
    fogColor: linearColor(0x4ea5c9),
    fogDensity: 0.0092,
    sandDryColor: linearColor(0x7c8e9f),
    sandWetColor: linearColor(0x475a6d),
    seabedDeepColor: linearColor(0x284760),
    depthDensity: 1.75,
    causticMaxDepth: 1.4,
    foamWidth: 0.3,
    waveScale: 1.12,
    isSand: false,
  },
  archipelago: {
    shallowColor: linearColor(0x60eadf),
    midColor: linearColor(0x1cb2d6),
    deepColor: linearColor(0x0a5d8c),
    foamColor: linearColor(0xf7feff),
    causticColor: linearColor(0xb3fff6),
    skyHorizonColor: linearColor(0x9ee8fc),
    fogColor: linearColor(0x32bedb),
    fogDensity: 0.0078,
    sandDryColor: linearColor(0xf5dea6),
    sandWetColor: linearColor(0xc59f5c),
    seabedDeepColor: linearColor(0x47888d),
    depthDensity: 1.5,
    causticMaxDepth: 1.5,
    foamWidth: 0.28,
    waveScale: 0.85,
    isSand: true,
  },
};

export interface IslandShoreProfile {
  rx: number;
  rz: number;
  seed: number;
}

export const ISLAND_SHORE_PROFILES: Record<BiomeType, IslandShoreProfile> = {
  meadow: { rx: 8.2, rz: 7.6, seed: 0.8 },
  autumn: { rx: 8.1, rz: 7.7, seed: 2.4 },
  tropical: { rx: 8.7, rz: 7.9, seed: 4.2 },
  alpine: { rx: 8.0, rz: 7.4, seed: 6.2 },
};

function shoreWobble(angle: number, seed: number): number {
  return (
    1.0 +
    0.072 * Math.sin(angle * 3.0 + seed) +
    0.042 * Math.cos(angle * 5.0 - seed * 1.4) +
    0.022 * Math.sin(angle * 7.0 + seed * 0.7)
  );
}

const GLSL_QUALITY_DEFINES = QUALITY.lowShaderQuality ? "#define BC_LOW_QUALITY\n" : "";

const GLSL_NOISE_AND_CAUSTICS = /* glsl */ `${GLSL_QUALITY_DEFINES}
float hash21(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

vec2 hash22(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.xx + p3.yz) * p3.zy);
}

float valueNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  float a = hash21(i);
  float b = hash21(i + vec2(1.0, 0.0));
  float c = hash21(i + vec2(0.0, 1.0));
  float d = hash21(i + vec2(1.0, 1.0));
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  mat2 rot = mat2(0.80, 0.60, -0.60, 0.80);
  for (int i = 0; i < 3; i++) {
    v += a * valueNoise(p);
    p = rot * p * 2.03 + vec2(17.1, 31.7);
    a *= 0.5;
  }
  return v;
}

float voronoiCaustic(vec2 p, float t) {
  vec2 n = floor(p);
  vec2 f = fract(p);
  float md1 = 8.0;
  float md2 = 8.0;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 g = vec2(float(i), float(j));
      vec2 o = hash22(n + g);
      vec2 pt = 0.5 + 0.42 * sin(t + 6.28318 * o);
      vec2 r = g + pt - f;
      float d = dot(r, r);
      if (d < md1) {
        md2 = md1;
        md1 = d;
      } else if (d < md2) {
        md2 = d;
      }
    }
  }
  float edge = sqrt(md2) - sqrt(md1);
  return pow(1.0 - clamp(edge * 2.2, 0.0, 1.0), 3.4);
}

vec3 dualCausticsRGB(vec2 worldXZ, float t) {
  vec2 p1 = worldXZ * 1.15 + vec2(t * 0.14, -t * 0.11);
  vec2 p2 = worldXZ * 1.62 + vec2(-t * 0.17, t * 0.13);

#ifdef BC_LOW_QUALITY
  return vec3(clamp(0.58 * voronoiCaustic(p1, t * 0.85) + 0.42 * voronoiCaustic(p2, t * 1.12), 0.0, 1.0));
#else
  float disp = 0.045;
  float r = 0.58 * voronoiCaustic(p1 + vec2(disp, 0.0), t * 0.85)
          + 0.42 * voronoiCaustic(p2 - vec2(disp * 0.7, 0.0), t * 1.12);
  float g = 0.58 * voronoiCaustic(p1, t * 0.85)
          + 0.42 * voronoiCaustic(p2, t * 1.12);
  float b = 0.58 * voronoiCaustic(p1 - vec2(0.0, disp), t * 0.85)
          + 0.42 * voronoiCaustic(p2 + vec2(0.0, disp * 0.7), t * 1.12);

  return clamp(vec3(r, g, b), 0.0, 1.0);
#endif
}
`;

export interface AnimatedOcean {
  mesh: THREE.Mesh;
  waterLevel: number;
  setBiome: (biome: WaterBiomeKey) => void;
  update: (elapsed: number) => void;
  renderDepth: (
    renderer: THREE.WebGLRenderer,
    scene: THREE.Scene,
    camera: THREE.PerspectiveCamera,
  ) => void;
  dispose: () => void;
}

export interface CreateStylizedOceanOptions {
  biome?: WaterBiomeKey;
  waterLevel?: number;
}

const OCEAN_VERTEX_SHADER = /* glsl */ `
uniform float uTime;
uniform float uWaveScale;
uniform float uHalfSize;

varying vec3 vWorldPos;
varying vec3 vNormal;
varying float vWaveHeight;
varying float vViewDist;

void addWaveOctave(
  vec2 xz,
  vec2 dir,
  float freq,
  float amp,
  float speed,
  float steepness,
  float damping,
  inout vec3 offset,
  inout vec3 dPdx,
  inout vec3 dPdz
) {
  float phase = dot(dir, xz) * freq + uTime * speed;
  float s = sin(phase);
  float c = cos(phase);
  float a = amp * damping;

  offset.x += dir.x * steepness * a * c;
  offset.z += dir.y * steepness * a * c;
  offset.y += a * s;

  float wa = freq * a;
  dPdx += vec3(-dir.x * dir.x * steepness * wa * s, dir.x * wa * c, -dir.x * dir.y * steepness * wa * s);
  dPdz += vec3(-dir.x * dir.y * steepness * wa * s, dir.y * wa * c, -dir.y * dir.y * steepness * wa * s);
}

void main() {
  vec4 worldBase = modelMatrix * vec4(position, 1.0);
  float radialDist = length(worldBase.xz);
  float damping = (1.0 - smoothstep(uHalfSize * 0.45, uHalfSize * 0.92, radialDist)) * uWaveScale;

  vec3 offset = vec3(0.0);
  vec3 dPdx = vec3(1.0, 0.0, 0.0);
  vec3 dPdz = vec3(0.0, 0.0, 1.0);

  addWaveOctave(worldBase.xz, normalize(vec2(0.84, 0.54)), 0.58, 0.052, 1.45, 0.42, damping, offset, dPdx, dPdz);
  addWaveOctave(worldBase.xz, normalize(vec2(-0.62, 0.78)), 0.92, 0.036, 1.85, 0.36, damping, offset, dPdx, dPdz);
  addWaveOctave(worldBase.xz, normalize(vec2(0.32, -0.95)), 1.48, 0.022, 2.25, 0.30, damping, offset, dPdx, dPdz);
  addWaveOctave(worldBase.xz, normalize(vec2(-0.91, -0.41)), 2.25, 0.013, 2.75, 0.25, damping, offset, dPdx, dPdz);

  vec3 displacedWorld = worldBase.xyz + offset;
  vec3 displacedNormal = normalize(cross(dPdz, dPdx));

  vWorldPos = displacedWorld;
  vNormal = displacedNormal;
  vWaveHeight = offset.y;

  vec4 mvPos = viewMatrix * vec4(displacedWorld, 1.0);
  vViewDist = -mvPos.z;
  gl_Position = projectionMatrix * mvPos;
}
`;

const OCEAN_FRAGMENT_SHADER = /* glsl */ `
#include <packing>

uniform float uTime;
uniform sampler2D tDepth;
uniform vec2 uResolution;
uniform float uCameraNear;
uniform float uCameraFar;

uniform vec3 uShallowColor;
uniform vec3 uMidColor;
uniform vec3 uDeepColor;
uniform vec3 uFoamColor;
uniform vec3 uCausticColor;
uniform vec3 uSkyHorizonColor;
uniform vec3 uFogColor;
uniform float uFogDensity;

uniform float uDepthDensity;
uniform float uCausticMaxDepth;
uniform float uFoamWidth;
uniform float uWaveScale;

varying vec3 vWorldPos;
varying vec3 vNormal;
varying float vWaveHeight;
varying float vViewDist;

${GLSL_NOISE_AND_CAUSTICS}

void main() {
  vec2 screenUV = gl_FragCoord.xy / max(uResolution, vec2(1.0));
  float rawSceneDepth = texture2D(tDepth, screenUV).x;
  float sceneLinear = -perspectiveDepthToViewZ(rawSceneDepth, uCameraNear, uCameraFar);
  float waterLinear = -perspectiveDepthToViewZ(gl_FragCoord.z, uCameraNear, uCameraFar);

  vec3 V = normalize(cameraPosition - vWorldPos);
  float rawDelta = max(0.0, sceneLinear - waterLinear);
  float waterDepth = rawDelta * max(0.32, abs(V.y));

  // Procedural animated micro-ripples on surface normal
  vec2 rUV1 = vWorldPos.xz * 1.45 + vec2(uTime * 0.22, uTime * 0.16);
#ifdef BC_LOW_QUALITY
  float nx = valueNoise(rUV1 + vec2(0.08, 0.0)) - valueNoise(rUV1 - vec2(0.08, 0.0));
  float nz = valueNoise(rUV1 + vec2(0.0, 0.08)) - valueNoise(rUV1 - vec2(0.0, 0.08));
#else
  vec2 rUV2 = vWorldPos.xz * 2.35 + vec2(-uTime * 0.19, uTime * 0.24);
  float nx = (valueNoise(rUV1 + vec2(0.08, 0.0)) - valueNoise(rUV1 - vec2(0.08, 0.0)))
           + 0.65 * (valueNoise(rUV2 + vec2(0.08, 0.0)) - valueNoise(rUV2 - vec2(0.08, 0.0)));
  float nz = (valueNoise(rUV1 + vec2(0.0, 0.08)) - valueNoise(rUV1 - vec2(0.0, 0.08)))
           + 0.65 * (valueNoise(rUV2 + vec2(0.0, 0.08)) - valueNoise(rUV2 - vec2(0.0, 0.08)));
#endif

  vec3 N = normalize(vNormal + vec3(nx * 0.22, 0.0, nz * 0.22));

  // Exponential depth absorption gradient
  float depthFactor = 1.0 - exp(-waterDepth * uDepthDensity);
  vec3 waterCol = mix(uShallowColor, uMidColor, smoothstep(0.0, 0.45, depthFactor));
  waterCol = mix(waterCol, uDeepColor, smoothstep(0.42, 1.0, depthFactor));

  // Refracted underwater caustics in shallow zones
  vec2 refractedXZ = vWorldPos.xz + N.xz * (0.28 + 0.18 * min(waterDepth, 1.0));
  vec3 caustics = dualCausticsRGB(refractedXZ, uTime * 1.15);
  float causticFade = smoothstep(0.02, 0.22, waterDepth) * (1.0 - smoothstep(0.32, uCausticMaxDepth, waterDepth));
  waterCol += caustics * uCausticColor * (0.48 * causticFade);

  // Stylized multi-layer shoreline foam
  float foamNoise = fbm(vWorldPos.xz * 2.7 + vec2(uTime * 0.18, -uTime * 0.14));
  float foamCells = valueNoise(vWorldPos.xz * 6.8 + vec2(-uTime * 0.25, uTime * 0.21));

  // 1) Organic contact foam hugging beaches, quays, rocks, boats, and floes
  float contactMask = 1.0 - smoothstep(uFoamWidth * 0.14, uFoamWidth * 0.34, waterDepth + (foamNoise - 0.5) * 0.08);
  float contactBreakup = smoothstep(0.24, 0.62, foamCells + contactMask * 0.48);
  float contactFoam = contactMask * contactBreakup;

  // 2) Animated advancing/receding shore-break foam ribbons
  float shoreZone = (1.0 - smoothstep(uFoamWidth * 0.12, uFoamWidth, waterDepth))
                  * smoothstep(0.01, uFoamWidth * 0.18, waterDepth);
  float wavePhase = waterDepth * 13.5 - uTime * 2.5 + foamNoise * 4.5;
  float ribbon = smoothstep(0.46, 0.88, sin(wavePhase));
  float ribbonMask = shoreZone * ribbon * smoothstep(0.30, 0.72, foamCells + 0.22);

  // 3) Subtle stylized wave-crest foam on steep open-ocean peaks
  float crestMask = smoothstep(0.048 * uWaveScale, 0.088 * uWaveScale, vWaveHeight)
                  * smoothstep(0.45, 0.85, foamNoise)
                  * smoothstep(0.4, 1.4, waterDepth);

  float totalFoam = clamp(max(contactFoam, ribbonMask * 0.92) + crestMask * 0.45, 0.0, 1.0);
  waterCol = mix(waterCol, uFoamColor, totalFoam);

  // Stylized Schlick Fresnel + Sun Specular & Twinkling Sparkles
  vec3 L = normalize(vec3(16.0, 17.0, 13.0));
  float ndotv = max(dot(N, V), 0.0);
  float fresnel = 0.04 + 0.96 * pow(1.0 - ndotv, 4.0);
  waterCol = mix(waterCol, uSkyHorizonColor, fresnel * 0.38 * (1.0 - totalFoam * 0.75));

  vec3 H = normalize(L + V);
  float specBase = pow(max(dot(N, H), 0.0), 92.0);
  float specCrisp = smoothstep(0.32, 0.75, specBase) * 0.55 + specBase * 0.45;
  float sparkleNoise = valueNoise(vWorldPos.xz * 7.5 + vec2(uTime * 1.4, -uTime * 1.1));
  float sparkle = pow(max(dot(N, H), 0.0), 28.0) * smoothstep(0.74, 0.95, sparkleNoise) * 0.95;
  waterCol += vec3(1.0, 0.94, 0.78) * (specCrisp * 1.1 + sparkle * 1.18) * (1.0 - totalFoam * 0.6);

  // Translucent shallow water so submerged sandy beaches & seabed caustics shine through,
  // ramping smoothly to fully opaque in deep water so submerged shelf edges vanish cleanly.
  float alpha = mix(0.24, 1.0, smoothstep(0.0, 1.15, waterDepth));
  alpha = max(alpha, totalFoam * 0.95);

  // Distance horizon fog matching scene.fog (FogExp2)
  float fogFactor = 1.0 - exp(-uFogDensity * uFogDensity * vViewDist * vViewDist);
  waterCol = mix(waterCol, uFogColor, clamp(fogFactor, 0.0, 1.0));
  alpha = mix(alpha, 1.0, clamp(fogFactor * 0.85, 0.0, 1.0));

  gl_FragColor = vec4(waterCol, alpha);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}
`;

export function createStylizedOcean(
  scene: THREE.Scene,
  size = 180,
  options: CreateStylizedOceanOptions = {},
): AnimatedOcean {
  const initialBiome: WaterBiomeKey = options.biome ?? "archipelago";
  const waterLevel = options.waterLevel ?? -0.36;
  const palette = WATER_BIOME_PALETTES[initialBiome];

  scene.background = palette.fogColor.clone();
  scene.fog = new THREE.FogExp2(palette.fogColor.getHex(), palette.fogDensity);

  const depthTexture = new THREE.DepthTexture(1, 1);
  depthTexture.format = THREE.DepthFormat;
  depthTexture.type = THREE.UnsignedIntType;
  depthTexture.minFilter = THREE.NearestFilter;
  depthTexture.magFilter = THREE.NearestFilter;

  const depthTarget = new THREE.WebGLRenderTarget(1, 1, {
    minFilter: THREE.NearestFilter,
    magFilter: THREE.NearestFilter,
    depthBuffer: true,
    depthTexture,
  });
  depthTarget.texture.generateMipmaps = false;

  const uniforms = {
    uTime: { value: 0 },
    uHalfSize: { value: size * 0.5 },
    tDepth: { value: depthTexture },
    uResolution: { value: new THREE.Vector2(1, 1) },
    uCameraNear: { value: 0.1 },
    uCameraFar: { value: 180 },
    uShallowColor: { value: palette.shallowColor.clone() },
    uMidColor: { value: palette.midColor.clone() },
    uDeepColor: { value: palette.deepColor.clone() },
    uFoamColor: { value: palette.foamColor.clone() },
    uCausticColor: { value: palette.causticColor.clone() },
    uSkyHorizonColor: { value: palette.skyHorizonColor.clone() },
    uFogColor: { value: palette.fogColor.clone() },
    uFogDensity: { value: palette.fogDensity },
    uDepthDensity: { value: palette.depthDensity },
    uCausticMaxDepth: { value: palette.causticMaxDepth },
    uFoamWidth: { value: palette.foamWidth },
    uWaveScale: { value: palette.waveScale },
  };

  const geo = new THREE.PlaneGeometry(size, size, QUALITY.oceanSegments, QUALITY.oceanSegments);
  geo.rotateX(-Math.PI / 2);

  const mat = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: OCEAN_VERTEX_SHADER,
    fragmentShader: OCEAN_FRAGMENT_SHADER,
    transparent: true,
    depthWrite: false,
    fog: false,
  });

  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.y = waterLevel;
  mesh.renderOrder = 2;
  scene.add(mesh);

  const drawingSize = new THREE.Vector2();

  return {
    mesh,
    waterLevel,
    setBiome(biome: WaterBiomeKey) {
      const next = WATER_BIOME_PALETTES[biome];
      uniforms.uShallowColor.value.copy(next.shallowColor);
      uniforms.uMidColor.value.copy(next.midColor);
      uniforms.uDeepColor.value.copy(next.deepColor);
      uniforms.uFoamColor.value.copy(next.foamColor);
      uniforms.uCausticColor.value.copy(next.causticColor);
      uniforms.uSkyHorizonColor.value.copy(next.skyHorizonColor);
      uniforms.uFogColor.value.copy(next.fogColor);
      uniforms.uFogDensity.value = next.fogDensity;
      uniforms.uDepthDensity.value = next.depthDensity;
      uniforms.uCausticMaxDepth.value = next.causticMaxDepth;
      uniforms.uFoamWidth.value = next.foamWidth;
      uniforms.uWaveScale.value = next.waveScale;

      if (scene.background instanceof THREE.Color) {
        scene.background.copy(next.fogColor);
      } else {
        scene.background = next.fogColor.clone();
      }
      if (scene.fog instanceof THREE.FogExp2) {
        scene.fog.color.copy(next.fogColor);
        scene.fog.density = next.fogDensity;
      } else {
        scene.fog = new THREE.FogExp2(next.fogColor.getHex(), next.fogDensity);
      }
    },
    update(elapsed: number) {
      uniforms.uTime.value = elapsed;
    },
    renderDepth(
      renderer: THREE.WebGLRenderer,
      targetScene: THREE.Scene,
      camera: THREE.PerspectiveCamera,
    ) {
      renderer.getDrawingBufferSize(drawingSize);
      const w = Math.max(1, Math.floor(drawingSize.x));
      const h = Math.max(1, Math.floor(drawingSize.y));
      const dw = Math.max(1, Math.floor(w * QUALITY.depthPassScale));
      const dh = Math.max(1, Math.floor(h * QUALITY.depthPassScale));
      if (depthTarget.width !== dw || depthTarget.height !== dh) {
        depthTarget.setSize(dw, dh);
      }
      uniforms.uResolution.value.set(w, h);
      uniforms.uCameraNear.value = camera.near;
      uniforms.uCameraFar.value = camera.far;

      const prevTarget = renderer.getRenderTarget();
      const prevShadowEnabled = renderer.shadowMap.enabled;
      mesh.visible = false;
      renderer.shadowMap.enabled = false;
      renderer.setRenderTarget(depthTarget);
      renderer.clear(true, true, false);
      renderer.render(targetScene, camera);
      renderer.setRenderTarget(prevTarget);
      renderer.shadowMap.enabled = prevShadowEnabled;
      mesh.visible = true;
    },
    dispose() {
      mesh.removeFromParent();
      geo.dispose();
      mat.dispose();
      depthTexture.dispose();
      depthTarget.dispose();
    },
  };
}

const BEACH_SHELF_VERTEX_SHADER = /* glsl */ `
varying vec3 vWorldPos;
varying vec3 vWorldNormal;
varying float vViewDist;

void main() {
  vec4 worldPos = modelMatrix * vec4(position, 1.0);
  vWorldPos = worldPos.xyz;
  vWorldNormal = normalize(mat3(modelMatrix) * normal);

  vec4 mvPos = viewMatrix * worldPos;
  vViewDist = -mvPos.z;
  gl_Position = projectionMatrix * mvPos;
}
`;

const BEACH_SHELF_FRAGMENT_SHADER = /* glsl */ `
uniform float uTime;
uniform float uWaterLevel;
uniform vec3 uSandDryColor;
uniform vec3 uSandWetColor;
uniform vec3 uSeabedDeepColor;
uniform vec3 uCausticColor;
uniform vec3 uFoamColor;
uniform vec3 uFogColor;
uniform float uFogDensity;
uniform float uIsSand;

varying vec3 vWorldPos;
varying vec3 vWorldNormal;
varying float vViewDist;

${GLSL_NOISE_AND_CAUSTICS}

void main() {
  vec3 N = normalize(vWorldNormal);
  vec3 V = normalize(cameraPosition - vWorldPos);
  vec3 L = normalize(vec3(16.0, 17.0, 13.0));

  // Swash height oscillating gently along the beach
  float swashNoise = fbm(vWorldPos.xz * 0.95);
  float swashOffset = sin(uTime * 1.45 + swashNoise * 3.8) * 0.045;
  float relY = vWorldPos.y - (uWaterLevel + swashOffset);

  // Dry -> wet sand/shoal -> deeper seabed transition
  float wetMask = 1.0 - smoothstep(-0.02, 0.14, relY);
  float deepMask = smoothstep(0.05, 1.35, max(0.0, uWaterLevel - vWorldPos.y));

  vec3 baseAlbedo = mix(uSandDryColor, uSandWetColor, wetMask);
  baseAlbedo = mix(baseAlbedo, uSeabedDeepColor, deepMask * 0.85);

  // Wind-blown sand ripples or rocky pebble micro-variation
  if (uIsSand > 0.5) {
    float ripple = sin(vWorldPos.x * 5.2 + vWorldPos.z * 3.4 + fbm(vWorldPos.xz * 1.6) * 2.5);
    baseAlbedo *= 1.0 + ripple * 0.032 * (1.0 - deepMask * 0.7);
  } else {
    float pebble = fbm(vWorldPos.xz * 3.8);
    baseAlbedo *= 0.88 + pebble * 0.24;
  }

  // Storybook sun + hemisphere lighting
  float ndotl = max(dot(N, L), 0.0);
  float hemi = 0.5 + 0.5 * N.y;
  vec3 directLight = vec3(1.0, 0.96, 0.86) * (ndotl * 1.25);
  vec3 ambientLight = mix(vec3(0.32, 0.44, 0.48), vec3(0.76, 0.90, 0.96), hemi) * 0.78;

  vec3 litCol = baseAlbedo * (ambientLight + directLight);

  // Wet shoreline specular sheen + dry sand sparkles
  vec3 H = normalize(L + V);
  float wetSpec = pow(max(dot(N, H), 0.0), 48.0) * wetMask * (1.0 - deepMask) * 0.36;
  litCol += vec3(1.0, 0.97, 0.88) * wetSpec;

  if (uIsSand > 0.5) {
    float grainNoise = valueNoise(vWorldPos.xz * 26.0 + vec2(uTime * 0.15, -uTime * 0.1));
    float drySparkle = smoothstep(0.84, 0.98, grainNoise) * (1.0 - wetMask) * ndotl * 0.28;
    litCol += vec3(1.0, 0.96, 0.85) * drySparkle;
  }

  // Vivid dual-layer animated Voronoi underwater caustics across submerged sandbar
  if (vWorldPos.y < uWaterLevel + 0.06) {
    float subDepth = max(0.0, uWaterLevel - vWorldPos.y);
    vec3 caustics = dualCausticsRGB(vWorldPos.xz, uTime * 1.15);
    float depthFade = smoothstep(-0.06, 0.05, subDepth) * (1.0 - smoothstep(0.65, 1.85, subDepth));
    litCol += caustics * uCausticColor * (0.72 * depthFade);

    // Subtle waterline foam kiss right at the swash edge
    float edgeKiss = 1.0 - smoothstep(0.0, 0.045, abs(relY));
    litCol = mix(litCol, uFoamColor, edgeKiss * 0.35);
  }

  // Distance fog matching scene
  float fogFactor = 1.0 - exp(-uFogDensity * uFogDensity * vViewDist * vViewDist);
  litCol = mix(litCol, uFogColor, clamp(fogFactor, 0.0, 1.0));

  gl_FragColor = vec4(litCol, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}
`;

export interface BeachShelfOptions {
  waterLevel: number;
  scale?: number;
  yOffset?: number;
  maxOuterFactor?: number;
}

export interface BeachShelfResult {
  mesh: THREE.Mesh;
  uniforms: { uTime: { value: number } };
}

export function createIslandBeachShelf(
  biome: BiomeType,
  opts: BeachShelfOptions,
): BeachShelfResult {
  const profile = ISLAND_SHORE_PROFILES[biome];
  const palette = WATER_BIOME_PALETTES[biome];
  const maxOuter = opts.maxOuterFactor ?? 1.72;
  const xzScale = opts.scale ?? 1.0;
  const wl = opts.waterLevel;
  const angularSegments = 72;

  const ringProfiles: [number, number][] = [
    [0.95, wl - 0.01],
    [0.98, wl - 0.04],
    [1.02, wl - 0.08],
    [1.06, wl - 0.13],
    [1.10, wl - 0.18],
    [1.15, wl - 0.25],
    [1.20, wl - 0.34],
    [1.25, wl - 0.44],
    [1.30, wl - 0.56],
    [1.35, wl - 0.68],
    [1.35 + (maxOuter - 1.35) * 0.18, wl - 0.96],
    [1.35 + (maxOuter - 1.35) * 0.36, wl - 1.28],
    [1.35 + (maxOuter - 1.35) * 0.54, wl - 1.62],
    [1.35 + (maxOuter - 1.35) * 0.72, wl - 1.98],
    [1.35 + (maxOuter - 1.35) * 0.86, wl - 2.30],
    [maxOuter, wl - 2.65],
  ];

  const ringCount = ringProfiles.length;
  const positions: number[] = [];
  const uvs: number[] = [];
  const indices: number[] = [];

  for (let r = 0; r < ringCount; r++) {
    const [rFactor, y] = ringProfiles[r];
    const v = r / (ringCount - 1);
    for (let s = 0; s <= angularSegments; s++) {
      const u = s / angularSegments;
      const angle = u * Math.PI * 2;
      const w = shoreWobble(angle, profile.seed);
      const x = Math.cos(angle) * profile.rx * xzScale * w * rFactor;
      const z = -Math.sin(angle) * profile.rz * xzScale * w * rFactor;
      positions.push(x, y, z);
      uvs.push(u, v);
    }
  }

  const stride = angularSegments + 1;
  for (let r = 0; r < ringCount - 1; r++) {
    for (let s = 0; s < angularSegments; s++) {
      const a = r * stride + s;
      const b = a + 1;
      const c = (r + 1) * stride + s;
      const d = c + 1;
      // Outward-CCW winding so vertex normals point UP (+Y)
      indices.push(a, c, b);
      indices.push(b, c, d);
    }
  }

  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  geo.setAttribute("uv", new THREE.Float32BufferAttribute(uvs, 2));
  geo.setIndex(indices);
  geo.computeVertexNormals();
  geo.userData.disposeCustomResource = true;

  const uniforms = {
    uTime: { value: 0 },
    uWaterLevel: { value: opts.waterLevel },
    uSandDryColor: { value: palette.sandDryColor.clone() },
    uSandWetColor: { value: palette.sandWetColor.clone() },
    uSeabedDeepColor: { value: palette.seabedDeepColor.clone() },
    uCausticColor: { value: palette.causticColor.clone() },
    uFoamColor: { value: palette.foamColor.clone() },
    uFogColor: { value: palette.fogColor.clone() },
    uFogDensity: { value: palette.fogDensity },
    uIsSand: { value: palette.isSand ? 1.0 : 0.0 },
  };

  const mat = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: BEACH_SHELF_VERTEX_SHADER,
    fragmentShader: BEACH_SHELF_FRAGMENT_SHADER,
    transparent: false,
    depthWrite: true,
    fog: false,
  });
  mat.userData.disposeCustomResource = true;

  const mesh = new THREE.Mesh(geo, mat);
  if (opts.yOffset !== undefined) {
    mesh.position.y = opts.yOffset;
  }
  mesh.receiveShadow = true;

  return { mesh, uniforms };
}

type InlandWaterKind = "pond" | "lagoon" | "stream" | "cascade";

const INLAND_WATER_VERTEX_SHADER = /* glsl */ `
uniform float uTime;
uniform float uIsStream;

varying vec3 vWorldPos;
varying vec3 vNormal;
varying vec2 vUv;
varying float vViewDist;

void main() {
  vUv = uv;
  vec4 worldPos = modelMatrix * vec4(position, 1.0);
  float ripple = sin(worldPos.x * 4.5 + uTime * 2.1) * cos(worldPos.z * 4.2 - uTime * 1.8) * 0.004;
  if (uIsStream > 1.5) {
    ripple = sin(uv.y * 10.0 + uTime * 5.2 + uv.x * 4.0) * 0.003;
  } else if (uIsStream > 0.5) {
    ripple = sin(worldPos.z * 5.2 - uTime * 3.0 + worldPos.x * 2.5) * 0.004;
  }
  worldPos.y += ripple;

  vWorldPos = worldPos.xyz;
  vNormal = normalize(mat3(modelMatrix) * normal);

  vec4 mvPos = viewMatrix * worldPos;
  vViewDist = -mvPos.z;
  gl_Position = projectionMatrix * mvPos;
}
`;

const INLAND_WATER_FRAGMENT_SHADER = /* glsl */ `
uniform float uTime;
uniform float uIsStream;
uniform vec3 uShallowColor;
uniform vec3 uMidColor;
uniform vec3 uCausticColor;
uniform vec3 uFoamColor;
uniform vec3 uFogColor;
uniform float uFogDensity;

varying vec3 vWorldPos;
varying vec3 vNormal;
varying vec2 vUv;
varying float vViewDist;

${GLSL_NOISE_AND_CAUSTICS}

void main() {
  vec3 N = normalize(vNormal);
  vec3 V = normalize(cameraPosition - vWorldPos);
  vec3 L = normalize(vec3(16.0, 17.0, 13.0));

  vec2 flowOffset = uIsStream > 1.5
    ? vec2(0.0, uTime * 0.95)
    : (uIsStream > 0.5
      ? vec2(0.0, -uTime * 0.45)
      : vec2(uTime * 0.14, -uTime * 0.11));

  vec2 sampleXZ = uIsStream > 1.5 ? vec2(vUv.x * 2.0, vUv.y * 2.4) : vWorldPos.xz;
  vec2 rUV = sampleXZ * 2.8 + flowOffset * 1.4;
  float rnx = valueNoise(rUV + vec2(0.06, 0.0)) - valueNoise(rUV - vec2(0.06, 0.0));
  float rnz = valueNoise(rUV + vec2(0.0, 0.06)) - valueNoise(rUV - vec2(0.0, 0.06));
  N = normalize(N + vec3(rnx * 0.22, 0.0, rnz * 0.22));

  vec3 baseCol = mix(uShallowColor, uMidColor, 0.36 + 0.22 * fbm(sampleXZ * 1.8 + flowOffset));
  vec3 caustics = dualCausticsRGB(sampleXZ * 1.5 + flowOffset * 0.65, uTime * 1.25);
  baseCol += caustics * uCausticColor * 0.48;

  if (uIsStream > 1.5) {
    // Downward flowing waterfall cascade streaks + splash froth near bottom
    float cascadeStreak = smoothstep(0.46, 0.88, fbm(vec2(vUv.x * 5.0, vUv.y * 2.5 + uTime * 2.2)));
    float baseFroth = (1.0 - smoothstep(0.0, 0.18, vUv.y)) * 0.72;
    baseCol = mix(baseCol, uFoamColor, clamp(cascadeStreak * 0.52 + baseFroth, 0.0, 0.92));
  } else if (uIsStream > 0.5) {
    // Flowing glacial / stream current streaks
    float streak = smoothstep(0.55, 0.92, fbm(vec2(vWorldPos.x * 4.5, vWorldPos.z * 1.4 - uTime * 1.35)));
    baseCol = mix(baseCol, uFoamColor, streak * 0.34);
  } else {
    // Soft organic shore-rim highlight on ponds & lagoons
    float rimNoise = valueNoise(vWorldPos.xz * 4.2 + vec2(uTime * 0.2, -uTime * 0.16));
    float rim = smoothstep(0.68, 0.92, rimNoise) * 0.22;
    baseCol = mix(baseCol, uFoamColor, rim);
  }

  float fresnel = 0.04 + 0.96 * pow(1.0 - max(dot(N, V), 0.0), 4.0);
  baseCol = mix(baseCol, vec3(0.75, 0.95, 1.0), fresnel * 0.28);

  vec3 H = normalize(L + V);
  float spec = pow(max(dot(N, H), 0.0), 84.0) * 0.72;
  float sparkleNoise = valueNoise(sampleXZ * 9.0 + vec2(uTime * 1.6, -uTime * 1.2));
  float sparkle = pow(max(dot(N, H), 0.0), 22.0) * smoothstep(0.75, 0.95, sparkleNoise) * 0.65;
  baseCol += vec3(1.0, 0.97, 0.88) * (spec + sparkle);

  float fogFactor = 1.0 - exp(-uFogDensity * uFogDensity * vViewDist * vViewDist);
  baseCol = mix(baseCol, uFogColor, clamp(fogFactor, 0.0, 1.0));

  gl_FragColor = vec4(baseCol, 0.92);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}
`;

function createInlandWaterMaterial(
  kind: InlandWaterKind,
  biome: BiomeType,
): { material: THREE.ShaderMaterial; uniforms: { uTime: { value: number } } } {
  const palette = WATER_BIOME_PALETTES[biome];
  const isStreamVal = kind === "cascade" ? 2.0 : kind === "stream" ? 1.0 : 0.0;
  const uniforms = {
    uTime: { value: 0 },
    uIsStream: { value: isStreamVal },
    uShallowColor: { value: palette.shallowColor.clone() },
    uMidColor: { value: palette.midColor.clone() },
    uCausticColor: { value: palette.causticColor.clone() },
    uFoamColor: { value: palette.foamColor.clone() },
    uFogColor: { value: palette.fogColor.clone() },
    uFogDensity: { value: palette.fogDensity },
  };

  const material = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: INLAND_WATER_VERTEX_SHADER,
    fragmentShader: INLAND_WATER_FRAGMENT_SHADER,
    transparent: true,
    depthWrite: true,
    side: kind === "cascade" ? THREE.DoubleSide : THREE.FrontSide,
    fog: false,
  });
  material.userData.disposeCustomResource = true;

  return { material, uniforms };
}

function registerShaderUniforms(
  ownerGroup: THREE.Object3D,
  uniformObj: { uTime: { value: number } },
): void {
  if (!Array.isArray(ownerGroup.userData.shaderUniforms)) {
    ownerGroup.userData.shaderUniforms = [];
  }
  (ownerGroup.userData.shaderUniforms as { uTime: { value: number } }[]).push(uniformObj);
}

function enhanceBeachOrQuayMaterial(
  originalMat: THREE.MeshStandardMaterial,
  biome: BiomeType,
  waterLevel: number,
  isMini: boolean,
  isQuay: boolean,
): { material: THREE.MeshStandardMaterial; uniforms: { uTime: { value: number } } } {
  const palette = WATER_BIOME_PALETTES[biome];
  const mat = originalMat.clone();
  mat.userData.disposeCustomResource = true;

  const sharedUniforms = {
    uTime: { value: 0 },
    uWaterLevel: { value: waterLevel },
    uBeachWetTint: { value: palette.sandWetColor.clone() },
    uBeachCausticColor: { value: palette.causticColor.clone() },
    uBeachFoamColor: { value: palette.foamColor.clone() },
    uBeachIsSand: { value: palette.isSand && !isQuay ? 1.0 : 0.0 },
  };

  mat.customProgramCacheKey = () => `braincove-beach-${biome}-${isMini ? "mini" : "full"}-${isQuay ? "quay" : "shore"}`;

  mat.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, sharedUniforms);

    shader.vertexShader = shader.vertexShader
      .replace(
        "#include <common>",
        /* glsl */ `
#include <common>
varying vec3 vBeachWorldPos;
`,
      )
      .replace(
        "#include <project_vertex>",
        /* glsl */ `
#include <project_vertex>
vBeachWorldPos = (modelMatrix * vec4(transformed, 1.0)).xyz;
`,
      );

    shader.fragmentShader = shader.fragmentShader
      .replace(
        "#include <common>",
        /* glsl */ `
#include <common>
uniform float uTime;
uniform float uWaterLevel;
uniform vec3 uBeachWetTint;
uniform vec3 uBeachCausticColor;
uniform vec3 uBeachFoamColor;
uniform float uBeachIsSand;
varying vec3 vBeachWorldPos;

${GLSL_NOISE_AND_CAUSTICS}
`,
      )
      .replace(
        "#include <map_fragment>",
        /* glsl */ `
#include <map_fragment>
float bSwashNoise = fbm(vBeachWorldPos.xz * 1.05);
float bSwashWave = sin(uTime * 1.45 + bSwashNoise * 3.8) * 0.042;
float bRelY = vBeachWorldPos.y - (uWaterLevel + bSwashWave);
float bWetMask = 1.0 - smoothstep(-0.02, 0.16, bRelY);

if (uBeachIsSand > 0.5) {
  float bRipple = sin(vBeachWorldPos.x * 5.2 + vBeachWorldPos.z * 3.4 + bSwashNoise * 2.4);
  diffuseColor.rgb *= 1.0 + bRipple * 0.026 * (1.0 - bWetMask * 0.65);
}

diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * 0.68 + uBeachWetTint * 0.24, bWetMask * 0.72);

// Delicate waterline foam kiss
float bFoamLine = 1.0 - smoothstep(0.0, 0.042, abs(bRelY));
diffuseColor.rgb = mix(diffuseColor.rgb, uBeachFoamColor, bFoamLine * 0.36);
`,
      )
      .replace(
        "#include <roughnessmap_fragment>",
        /* glsl */ `
#include <roughnessmap_fragment>
float bWetRoughMask = 1.0 - smoothstep(-0.02, 0.16, vBeachWorldPos.y - uWaterLevel);
roughnessFactor = mix(roughnessFactor, 0.16, bWetRoughMask * 0.78);
if (uBeachIsSand > 0.5) {
  float bGrainSparkle = smoothstep(0.82, 0.98, valueNoise(vBeachWorldPos.xz * 26.0 + vec2(uTime * 0.15, -uTime * 0.1)));
  roughnessFactor = clamp(roughnessFactor - bGrainSparkle * (1.0 - bWetRoughMask) * 0.35, 0.08, 1.0);
}
`,
      )
      .replace(
        "#include <emissivemap_fragment>",
        /* glsl */ `
#include <emissivemap_fragment>
if (vBeachWorldPos.y < uWaterLevel + 0.06) {
  float bSubDepth = max(0.0, uWaterLevel - vBeachWorldPos.y);
  vec3 bCaustics = dualCausticsRGB(vBeachWorldPos.xz, uTime * 1.15);
  float bCausticFade = smoothstep(-0.06, 0.05, bSubDepth) * (1.0 - smoothstep(0.6, 1.8, bSubDepth));
  totalEmissiveRadiance += bCaustics * uBeachCausticColor * (0.62 * bCausticFade);
}
`,
      );
  };

  return { material: mat, uniforms: sharedUniforms };
}

export function enhanceTerrainWaterAndBeaches(
  terrainRoot: THREE.Object3D,
  biome: BiomeType,
  waterLevel: number,
  ownerGroup: THREE.Group,
  isMini = false,
): void {
  terrainRoot.traverse((obj) => {
    if (!(obj instanceof THREE.Mesh)) return;
    const name = obj.name.toLowerCase();

    if (name.includes("lily_pond")) {
      const { material, uniforms } = createInlandWaterMaterial("pond", biome);
      obj.material = material;
      registerShaderUniforms(ownerGroup, uniforms);
      return;
    }

    if (name.includes("cove_lagoon")) {
      const { material, uniforms } = createInlandWaterMaterial("lagoon", biome);
      obj.material = material;
      registerShaderUniforms(ownerGroup, uniforms);
      return;
    }

    if (name.includes("frozen_stream")) {
      const { material, uniforms } = createInlandWaterMaterial("stream", biome);
      obj.material = material;
      registerShaderUniforms(ownerGroup, uniforms);
      return;
    }

    const isShoreMesh =
      name.includes("beach") ||
      name.includes("shore") ||
      name.includes("fjord_base") ||
      name.includes("harbor_quay");

    if (isShoreMesh && obj.material instanceof THREE.MeshStandardMaterial) {
      const isQuay = name.includes("harbor_quay");
      const { material, uniforms } = enhanceBeachOrQuayMaterial(
        obj.material,
        biome,
        waterLevel,
        isMini,
        isQuay,
      );
      obj.material = material;
      registerShaderUniforms(ownerGroup, uniforms);
    }
  });
}

export function enhanceDecorWaterMeshes(
  root: THREE.Object3D,
  biome: BiomeType,
  ownerGroup: THREE.Group,
): void {
  root.traverse((obj) => {
    if (!(obj instanceof THREE.Mesh)) return;
    const name = obj.name.toLowerCase();
    let kind: InlandWaterKind | null = null;
    if (name.includes("decor_water_cascade")) {
      kind = "cascade";
    } else if (name.includes("decor_water_stream")) {
      kind = "stream";
    } else if (name.includes("decor_water_lagoon")) {
      kind = "lagoon";
    } else if (name.includes("decor_water_pond")) {
      kind = "pond";
    }
    if (!kind) return;

    const { material, uniforms } = createInlandWaterMaterial(kind, biome);
    obj.material = material;
    registerShaderUniforms(ownerGroup, uniforms);
  });
}

export function updateTerrainShaders(
  root: THREE.Object3D | null | undefined,
  elapsed: number,
): void {
  if (!root) return;
  root.traverse((obj) => {
    const list = obj.userData.shaderUniforms as { uTime: { value: number } }[] | undefined;
    if (!Array.isArray(list)) return;
    for (const u of list) {
      u.uTime.value = elapsed;
    }
  });
}

export function disposeTerrainCustomResources(
  root: THREE.Object3D | null | undefined,
): void {
  if (!root) return;
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      if (obj.geometry?.userData?.disposeCustomResource) {
        obj.geometry.dispose();
      }
      if (Array.isArray(obj.material)) {
        for (const m of obj.material) {
          if (m?.userData?.disposeCustomResource) {
            m.dispose();
          }
        }
      } else if (obj.material?.userData?.disposeCustomResource) {
        obj.material.dispose();
      }
    }
    if (Array.isArray(obj.userData.shaderUniforms)) {
      obj.userData.shaderUniforms = [];
    }
  });
}
