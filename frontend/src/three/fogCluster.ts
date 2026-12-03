import * as THREE from "three";
import { QUALITY } from "./quality";

interface CloudBillboardData {
  sprite: THREE.Sprite;
  basePos: THREE.Vector3;
  baseSize: number;
  baseOpacity: number;
  phase: number;
  speed: number;
  orbitRadius: number;
}

interface VolumeLobeData {
  mesh: THREE.Mesh;
  material: THREE.ShaderMaterial;
  basePos: THREE.Vector3;
  baseScale: THREE.Vector3;
  phase: number;
  speed: number;
  baseOpacity: number;
}

interface SparkleParticle {
  mesh: THREE.Mesh;
  velocity: THREE.Vector3;
  life: number;
  maxLife: number;
}

const SPARKLE_COLORS = [0xffe066, 0xfff3b0, 0xffb703, 0xffd166];

// --- Procedural 256x256 FBM Cloud Textures (cached once) ---

let cachedCloudTextures: THREE.CanvasTexture[] | null = null;

function hash2(x: number, y: number, seed: number): number {
  const n = Math.sin(x * 127.1 + y * 311.7 + seed * 74.7) * 43758.5453123;
  return n - Math.floor(n);
}

function vNoise(x: number, y: number, seed: number): number {
  const ix = Math.floor(x);
  const iy = Math.floor(y);
  const fx = x - ix;
  const fy = y - iy;
  const ux = fx * fx * (3 - 2 * fx);
  const uy = fy * fy * (3 - 2 * fy);
  const a = hash2(ix, iy, seed);
  const b = hash2(ix + 1, iy, seed);
  const c = hash2(ix, iy + 1, seed);
  const d = hash2(ix + 1, iy + 1, seed);
  return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy;
}

function fbm2(x: number, y: number, seed: number): number {
  let val = 0;
  let amp = 0.52;
  let freq = 1;
  for (let i = 0; i < 4; i++) {
    val += amp * vNoise(x * freq, y * freq, seed + i * 19.3);
    freq *= 2.05;
    amp *= 0.5;
  }
  return val;
}

function makeCloudWispTexture(seed: number): THREE.CanvasTexture {
  const size = 256;
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");

  if (ctx) {
    const img = ctx.createImageData(size, size);
    const data = img.data;

    for (let py = 0; py < size; py++) {
      const ny = (py / size) * 2 - 1;
      for (let px = 0; px < size; px++) {
        const nx = (px / size) * 2 - 1;
        const dist = Math.hypot(nx, ny);
        const radial = Math.max(0, 1 - dist);
        const baseMask = Math.pow(radial, 1.55);

        const n = fbm2(nx * 2.6 + 4.1, ny * 2.6 + 2.7, seed);
        const wisp = fbm2(nx * 5.2 - 1.3, ny * 5.2 + 5.8, seed + 7.1);
        const alphaF = THREE.MathUtils.clamp(
          baseMask * (0.58 + n * 0.65 + (wisp - 0.5) * 0.35),
          0,
          1,
        );
        const smoothAlpha = alphaF * alphaF * (3 - 2 * alphaF);

        // Soft sunlit top + misty cool lavender-grey underside
        const shade = THREE.MathUtils.clamp(0.55 - ny * 0.32 + (n - 0.5) * 0.25, 0, 1);
        const r = Math.round(THREE.MathUtils.lerp(186, 246, shade));
        const g = Math.round(THREE.MathUtils.lerp(178, 242, shade));
        const b = Math.round(THREE.MathUtils.lerp(212, 255, shade));

        const idx = (py * size + px) * 4;
        data[idx] = r;
        data[idx + 1] = g;
        data[idx + 2] = b;
        data[idx + 3] = Math.round(smoothAlpha * 235);
      }
    }
    ctx.putImageData(img, 0, 0);
  }

  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.needsUpdate = true;
  return tex;
}

export function getCloudWispTextures(): THREE.CanvasTexture[] {
  if (!cachedCloudTextures) {
    cachedCloudTextures = [
      makeCloudWispTexture(1.7),
      makeCloudWispTexture(11.3),
      makeCloudWispTexture(29.9),
    ];
  }
  return cachedCloudTextures;
}

// --- Smooth Fresnel-Dissolved Volumetric Cloud Shader ---

const CLOUD_LOBE_VERTEX = /* glsl */ `
uniform float uTime;
uniform float uPhase;

varying vec3 vWorldNormal;
varying vec3 vWorldPos;
varying vec3 vLocalPos;

void main() {
  vLocalPos = position;
  float billow = sin(position.x * 3.4 + uTime * 0.9 + uPhase) *
                 cos(position.y * 3.2 - uTime * 0.75 + uPhase) *
                 sin(position.z * 3.6 + uTime * 0.8 + uPhase * 0.7);
  vec3 displaced = position + normal * (billow * 0.14);

  vec4 worldPos = modelMatrix * vec4(displaced, 1.0);
  vWorldPos = worldPos.xyz;
  vWorldNormal = normalize(mat3(modelMatrix) * normal);
  gl_Position = projectionMatrix * viewMatrix * worldPos;
}
`;

const CLOUD_LOBE_FRAGMENT = /* glsl */ `
uniform float uTime;
uniform float uOpacity;
uniform float uPhase;

varying vec3 vWorldNormal;
varying vec3 vWorldPos;
varying vec3 vLocalPos;

float n2(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  float a = fract(sin(dot(i, vec2(127.1, 311.7))) * 43758.5453);
  float b = fract(sin(dot(i + vec2(1.0, 0.0), vec2(127.1, 311.7))) * 43758.5453);
  float c = fract(sin(dot(i + vec2(0.0, 1.0), vec2(127.1, 311.7))) * 43758.5453);
  float d = fract(sin(dot(i + vec2(1.0, 1.0), vec2(127.1, 311.7))) * 43758.5453);
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

void main() {
  vec3 N = normalize(vWorldNormal);
  vec3 V = normalize(cameraPosition - vWorldPos);
  vec3 L = normalize(vec3(16.0, 17.0, 13.0));

  float ndotv = max(dot(N, V), 0.0);
  float edgeFade = pow(ndotv, 1.35);

  float wisp = n2(vWorldPos.xz * 2.2 + vec2(uTime * 0.16, -uTime * 0.12) + uPhase) * 0.65
             + n2(vWorldPos.xy * 4.1 - vec2(uTime * 0.22, uTime * 0.14)) * 0.35;

  float sunWrap = clamp(dot(N, L) * 0.5 + 0.5, 0.0, 1.0);
  vec3 shadowCol = vec3(0.56, 0.52, 0.72);
  vec3 litCol = vec3(0.95, 0.94, 1.0);
  vec3 col = mix(shadowCol, litCol, smoothstep(0.18, 0.88, sunWrap * 0.8 + wisp * 0.25));

  float alpha = edgeFade * smoothstep(0.14, 0.68, wisp + 0.36) * uOpacity;
  gl_FragColor = vec4(col, alpha);
}
`;

// --- Ground Swirling Mist Veil Shader ---

const MIST_VEIL_VERTEX = /* glsl */ `
varying vec2 vUv;
void main() {
  vUv = uv;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`;

const MIST_VEIL_FRAGMENT = /* glsl */ `
uniform float uTime;
uniform float uOpacity;
varying vec2 vUv;

float h2(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float vn(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(h2(i), h2(i + vec2(1.0, 0.0)), u.x),
    mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), u.x),
    u.y
  );
}

void main() {
  vec2 centered = (vUv - 0.5) * 2.0;
  float r = length(centered);
  float ringMask = smoothstep(0.18, 0.55, r) * (1.0 - smoothstep(0.55, 1.0, r));
  float swirl = vn(centered * 3.0 + vec2(uTime * 0.24, -uTime * 0.18)) * 0.6
              + vn(centered * 5.8 - vec2(uTime * 0.3, uTime * 0.2)) * 0.4;
  float alpha = ringMask * smoothstep(0.18, 0.72, swirl) * uOpacity;
  vec3 col = mix(vec3(0.62, 0.58, 0.78), vec3(0.92, 0.90, 0.99), swirl);
  gl_FragColor = vec4(col, alpha);
}
`;

export function createMiniCloudMist(): THREE.Group {
  const group = new THREE.Group();
  const textures = getCloudWispTextures();
  const offsets: [number, number, number, number][] = [
    [-0.25, 0.38, 0.14, 0.92],
    [0.26, 0.42, -0.12, 0.96],
    [0.0, 0.58, 0.02, 1.04],
    [-0.18, 0.28, -0.24, 0.82],
    [0.20, 0.32, 0.24, 0.80],
  ];
  offsets.forEach(([x, y, z, s], idx) => {
    const mat = new THREE.SpriteMaterial({
      map: textures[idx % textures.length],
      color: 0xd8cef0,
      transparent: true,
      opacity: 0.90,
      depthWrite: false,
    });
    const sprite = new THREE.Sprite(mat);
    sprite.position.set(x, y, z);
    sprite.scale.set(s, s * 0.72, 1);
    group.add(sprite);
  });
  return group;
}

export class FogClusterController {
  public readonly group = new THREE.Group();
  private billboards: CloudBillboardData[] = [];
  private lobes: VolumeLobeData[] = [];
  private sharedSphereGeo: THREE.SphereGeometry;
  private veilMesh: THREE.Mesh;
  private veilMat: THREE.ShaderMaterial;
  private building: THREE.Object3D;
  private intensity: number;
  private heightScale: number;
  private clearing = false;
  private clearElapsed = 0;
  private readonly clearDuration = 1.45;
  private sparkles: SparkleParticle[] = [];
  private onClearedCallback?: () => void;

  constructor(building: THREE.Object3D, initialIntensity: number, heightScale = 1.0) {
    this.building = building;
    this.intensity = THREE.MathUtils.clamp(initialIntensity, 0.35, 1.0);
    this.heightScale = THREE.MathUtils.clamp(heightScale, 1.0, 1.85);
    this.sharedSphereGeo = new THREE.SphereGeometry(
      1,
      QUALITY.fogSphereWidthSegments,
      QUALITY.fogSphereHeightSegments,
    );

    this.veilMat = new THREE.ShaderMaterial({
      uniforms: {
        uTime: { value: 0 },
        uOpacity: { value: 0.55 },
      },
      vertexShader: MIST_VEIL_VERTEX,
      fragmentShader: MIST_VEIL_FRAGMENT,
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
    });
    const veilGeo = new THREE.PlaneGeometry(4.2, 4.2);
    veilGeo.rotateX(-Math.PI / 2);
    this.veilMesh = new THREE.Mesh(veilGeo, this.veilMat);
    this.veilMesh.position.y = 0.14;
    this.veilMesh.renderOrder = 3;
    this.group.add(this.veilMesh);

    this.buildVolumetricCloud();
    this.applyIntensity(this.intensity);
  }

  private buildVolumetricCloud(): void {
    const hs = this.heightScale;
    const textures = getCloudWispTextures();

    // 1. High-resolution Fresnel-dissolved soft inner volume lobes (zero hard edges!)
    const lobeSpecs: [number, number, number, number, number, number][] = [
      [0.0, 1.44 * hs, -0.06, 1.24, 0.74, 1.02],
      [-0.86, 1.08 * hs, -0.22, 0.94, 0.68, 0.88],
      [0.86, 1.10 * hs, -0.20, 0.94, 0.68, 0.88],
      [-0.60, 0.65 * hs, 0.44, 0.82, 0.54, 0.76],
      [0.62, 0.63 * hs, 0.42, 0.82, 0.54, 0.76],
      [0.02, 0.96 * hs, -0.72, 1.02, 0.70, 0.86],
      [0.0, 0.78 * hs, 0.58, 0.78, 0.52, 0.72],
    ];

    lobeSpecs.forEach(([x, y, z, sx, sy, sz], idx) => {
      const mat = new THREE.ShaderMaterial({
        uniforms: {
          uTime: { value: 0 },
          uOpacity: { value: 0.56 },
          uPhase: { value: idx * 1.37 },
        },
        vertexShader: CLOUD_LOBE_VERTEX,
        fragmentShader: CLOUD_LOBE_FRAGMENT,
        transparent: true,
        depthWrite: false,
      });
      const mesh = new THREE.Mesh(this.sharedSphereGeo, mat);
      mesh.position.set(x, y, z);
      mesh.scale.set(sx, sy, sz);
      mesh.renderOrder = 4;
      this.group.add(mesh);
      this.lobes.push({
        mesh,
        material: mat,
        basePos: new THREE.Vector3(x, y, z),
        baseScale: new THREE.Vector3(sx, sy, sz),
        phase: idx * 1.15,
        speed: 0.65 + (idx % 3) * 0.14,
        baseOpacity: 0.54,
      });
    });

    // 2. Layered procedural FBM cloud wisp sprites for realistic wispy atmospheric silhouette
    const spriteLayout: [number, number, number, number, number][] = [
      // Upper billowy cloud canopy
      [0.0, 1.78 * hs, -0.05, 2.35, 0.94],
      [-0.72, 1.60 * hs, -0.28, 2.04, 0.90],
      [0.74, 1.58 * hs, -0.25, 2.02, 0.90],
      [-0.36, 1.94 * hs, -0.18, 1.90, 0.86],
      [0.38, 1.90 * hs, -0.14, 1.88, 0.86],
      [0.04, 1.56 * hs, 0.44, 1.72, 0.78],
      [-0.62, 1.38 * hs, 0.34, 1.66, 0.78],
      [0.64, 1.40 * hs, 0.32, 1.64, 0.78],
      // Mid-level swirling fog shroud around walls
      [-1.18, 0.98 * hs, -0.18, 1.82, 0.88],
      [1.20, 0.94 * hs, -0.15, 1.82, 0.88],
      [-0.96, 1.14 * hs, -0.64, 1.84, 0.88],
      [0.98, 1.12 * hs, -0.62, 1.84, 0.88],
      [0.0, 1.20 * hs, -0.92, 2.02, 0.92],
      [-0.78, 0.80 * hs, 0.62, 1.48, 0.74],
      [0.80, 0.78 * hs, 0.60, 1.48, 0.74],
      [0.0, 0.86 * hs, 0.78, 1.42, 0.68],
      // Low drifting ground mist collar
      [-1.30, 0.48, 0.14, 1.68, 0.82],
      [1.32, 0.46, 0.12, 1.68, 0.82],
      [-0.90, 0.44, -0.82, 1.70, 0.84],
      [0.92, 0.46, -0.80, 1.70, 0.84],
      [0.0, 0.48, -1.08, 1.84, 0.86],
      [-1.02, 0.40, 0.72, 1.42, 0.70],
      [1.02, 0.40, 0.70, 1.42, 0.70],
    ];

    spriteLayout.forEach(([x, y, z, size, baseOp], idx) => {
      const mat = new THREE.SpriteMaterial({
        map: textures[idx % textures.length],
        color: idx % 3 === 0 ? 0xf3efff : 0xdcd5ee,
        transparent: true,
        opacity: baseOp,
        depthWrite: false,
      });
      const sprite = new THREE.Sprite(mat);
      sprite.position.set(x, y, z);
      sprite.scale.set(size * 1.18, size * 0.78, 1);
      sprite.renderOrder = 5;
      this.group.add(sprite);

      this.billboards.push({
        sprite,
        basePos: new THREE.Vector3(x, y, z),
        baseSize: size,
        baseOpacity: baseOp,
        phase: idx * 0.67,
        speed: 0.55 + (idx % 5) * 0.12,
        orbitRadius: 0.08 + (idx % 3) * 0.035,
      });
    });
  }

  public setIntensity(nextIntensity: number): void {
    if (this.clearing) return;
    this.intensity = THREE.MathUtils.clamp(nextIntensity, 0.35, 1.0);
    this.applyIntensity(this.intensity);
  }

  private applyIntensity(intensity: number): void {
    const clusterScale = 0.90 + 0.36 * intensity;
    const opacityMul = 0.78 + 0.38 * intensity;
    this.group.scale.setScalar(clusterScale);

    this.veilMat.uniforms.uOpacity.value = Math.min(0.95, 0.76 * opacityMul);
    for (const lobe of this.lobes) {
      lobe.material.uniforms.uOpacity.value = Math.min(0.92, lobe.baseOpacity * opacityMul);
    }
    for (const bb of this.billboards) {
      bb.sprite.material.opacity = Math.min(0.96, bb.baseOpacity * opacityMul);
    }

    this.dimBuilding(intensity);
  }

  private dimBuilding(intensity: number): void {
    const dimFactor = 1.0 - 0.48 * intensity;
    const fogTint = new THREE.Color(0x5b5274);

    this.building.traverse((obj) => {
      if (obj instanceof THREE.Mesh && obj.material instanceof THREE.MeshStandardMaterial) {
        const orig: THREE.Color | undefined = obj.userData.originalColor;
        if (orig) {
          obj.material.color
            .copy(orig)
            .multiplyScalar(dimFactor)
            .lerp(fogTint, 0.38 * intensity);
        }
        const origEmissive: number | undefined = obj.userData.originalEmissiveIntensity;
        if (typeof origEmissive === "number") {
          obj.material.emissiveIntensity = origEmissive * (1.0 - 0.7 * intensity);
        }
      }
    });
  }

  private restoreBuilding(progress: number): void {
    const t = THREE.MathUtils.clamp(progress, 0, 1);
    const bounce = t < 1 ? 1 + Math.sin(t * Math.PI) * 0.09 : 1;
    this.building.scale.setScalar(bounce);

    this.building.traverse((obj) => {
      if (obj instanceof THREE.Mesh && obj.material instanceof THREE.MeshStandardMaterial) {
        const orig: THREE.Color | undefined = obj.userData.originalColor;
        if (orig) {
          obj.material.color.lerp(orig, Math.min(1, t * 1.35));
        }
        const origEmissive: number | undefined = obj.userData.originalEmissiveIntensity;
        if (typeof origEmissive === "number") {
          obj.material.emissiveIntensity = THREE.MathUtils.lerp(
            obj.material.emissiveIntensity,
            origEmissive,
            t,
          );
        }
      }
    });
  }

  public triggerClear(onComplete?: () => void): void {
    if (this.clearing) return;
    this.clearing = true;
    this.clearElapsed = 0;
    this.onClearedCallback = onComplete;
    this.spawnSparkles();
  }

  private spawnSparkles(): void {
    const geo = new THREE.OctahedronGeometry(0.085, 0);
    for (let i = 0; i < 46; i++) {
      const mat = new THREE.MeshBasicMaterial({
        color: SPARKLE_COLORS[i % SPARKLE_COLORS.length],
        transparent: true,
        opacity: 1,
      });
      const mesh = new THREE.Mesh(geo, mat);
      const angle = (i / 46) * Math.PI * 2 + Math.random() * 0.4;
      const radius = 0.25 + Math.random() * 0.75;
      mesh.position.set(
        Math.cos(angle) * radius,
        0.35 + Math.random() * 0.9 * this.heightScale,
        Math.sin(angle) * radius,
      );
      this.group.add(mesh);

      const speedOut = 0.7 + Math.random() * 1.4;
      this.sparkles.push({
        mesh,
        velocity: new THREE.Vector3(
          Math.cos(angle) * speedOut,
          1.4 + Math.random() * 1.8,
          Math.sin(angle) * speedOut,
        ),
        life: 0,
        maxLife: 0.9 + Math.random() * 0.55,
      });
    }
  }

  public isClearing(): boolean {
    return this.clearing;
  }

  public update(elapsed: number, delta: number): boolean {
    this.veilMat.uniforms.uTime.value = elapsed;

    if (!this.clearing) {
      for (const lobe of this.lobes) {
        lobe.material.uniforms.uTime.value = elapsed;
        const t = elapsed * lobe.speed + lobe.phase;
        lobe.mesh.position.set(
          lobe.basePos.x + Math.cos(t * 0.6) * 0.06,
          lobe.basePos.y + Math.sin(t * 0.8) * 0.05,
          lobe.basePos.z + Math.sin(t * 0.55) * 0.06,
        );
        const pulse = 1 + Math.sin(t * 0.9) * 0.04;
        lobe.mesh.scale.set(
          lobe.baseScale.x * pulse,
          lobe.baseScale.y * pulse,
          lobe.baseScale.z * pulse,
        );
      }

      for (const bb of this.billboards) {
        const t = elapsed * bb.speed + bb.phase;
        bb.sprite.position.set(
          bb.basePos.x + Math.cos(t * 0.7) * bb.orbitRadius,
          bb.basePos.y + Math.sin(t * 0.9) * 0.06,
          bb.basePos.z + Math.sin(t * 0.65) * bb.orbitRadius,
        );
        const breathe = 1 + Math.sin(t * 0.8) * 0.05;
        bb.sprite.scale.set(bb.baseSize * 1.18 * breathe, bb.baseSize * 0.78 * breathe, 1);
      }
      return true;
    }

    this.clearElapsed += delta;
    const progress = Math.min(1, this.clearElapsed / this.clearDuration);
    const eased = 1 - Math.pow(1 - progress, 3);
    const opacityMul = 0.78 + 0.38 * this.intensity;

    this.veilMat.uniforms.uOpacity.value = Math.max(0, (1 - eased) * Math.min(0.95, 0.76 * opacityMul));

    for (const lobe of this.lobes) {
      lobe.material.uniforms.uTime.value = elapsed;
      lobe.material.uniforms.uOpacity.value = Math.max(
        0,
        (1 - eased) * lobe.baseOpacity * opacityMul,
      );
      lobe.mesh.position.y = lobe.basePos.y + eased * 2.2;
      const expand = 1 + eased * 0.42;
      lobe.mesh.scale.set(
        lobe.baseScale.x * expand,
        lobe.baseScale.y * (1 - eased * 0.4),
        lobe.baseScale.z * expand,
      );
    }

    for (const bb of this.billboards) {
      bb.sprite.position.y = bb.basePos.y + eased * 2.6;
      bb.sprite.position.x = bb.basePos.x * (1 + eased * 0.5);
      bb.sprite.position.z = bb.basePos.z * (1 + eased * 0.5);
      const expand = 1 + eased * 0.35;
      bb.sprite.scale.set(bb.baseSize * 1.18 * expand, bb.baseSize * 0.78 * expand, 1);
      bb.sprite.material.opacity = Math.max(0, (1 - eased) * bb.baseOpacity * opacityMul);
    }

    for (const sp of this.sparkles) {
      sp.life += delta;
      const p = Math.min(1, sp.life / sp.maxLife);
      sp.mesh.position.addScaledVector(sp.velocity, delta);
      sp.velocity.y -= 0.7 * delta;
      sp.mesh.rotation.y += delta * 6;
      sp.mesh.rotation.x += delta * 4;
      const mat = sp.mesh.material as THREE.MeshBasicMaterial;
      mat.opacity = 1 - p;
      sp.mesh.scale.setScalar(
        Math.max(0.01, (1 - p * 0.65) * (0.8 + Math.sin(sp.life * 18) * 0.25)),
      );
    }

    this.restoreBuilding(eased);

    if (progress >= 1) {
      this.dispose();
      this.onClearedCallback?.();
      return false;
    }
    return true;
  }

  public dispose(): void {
    this.sharedSphereGeo.dispose();
    this.veilMesh.geometry.dispose();
    this.veilMat.dispose();
    for (const lobe of this.lobes) {
      lobe.material.dispose();
    }
    for (const bb of this.billboards) {
      bb.sprite.material.dispose();
    }
    const disposedGeometries = new Set<THREE.BufferGeometry>();
    for (const sp of this.sparkles) {
      if (!disposedGeometries.has(sp.mesh.geometry)) {
        sp.mesh.geometry.dispose();
        disposedGeometries.add(sp.mesh.geometry);
      }
      if (Array.isArray(sp.mesh.material)) {
        sp.mesh.material.forEach((m) => m.dispose());
      } else {
        sp.mesh.material.dispose();
      }
    }
    this.lobes = [];
    this.billboards = [];
    this.sparkles = [];
    this.group.removeFromParent();
  }
}
