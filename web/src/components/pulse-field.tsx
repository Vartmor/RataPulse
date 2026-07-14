"use client";

import { Canvas, useFrame } from "@react-three/fiber";
import { useReducedMotion } from "framer-motion";
import { useMemo, useRef } from "react";
import * as THREE from "three";

const GRID = 26;
const SPACING = 0.52;
const COUNT = GRID * GRID;

/**
 * A grid of bars rising and falling like a load graph. Heights come from two
 * offset sine waves plus a radial pulse travelling outward from the centre, so
 * the field reads as a system under varying load rather than a flat ripple.
 */
function Bars({ animate }: { animate: boolean }) {
  const mesh = useRef<THREE.InstancedMesh>(null);
  const dummy = useMemo(() => new THREE.Object3D(), []);

  // Precompute each bar's grid position and its distance from the centre.
  const cells = useMemo(() => {
    const out: { x: number; z: number; dist: number }[] = [];
    const half = (GRID - 1) / 2;
    for (let i = 0; i < GRID; i++) {
      for (let j = 0; j < GRID; j++) {
        const x = (i - half) * SPACING;
        const z = (j - half) * SPACING;
        out.push({ x, z, dist: Math.hypot(x, z) });
      }
    }
    return out;
  }, []);

  const write = (t: number) => {
    const m = mesh.current;
    if (!m) return;
    for (let i = 0; i < COUNT; i++) {
      const { x, z, dist } = cells[i];
      const wave = Math.sin(x * 0.9 + t * 1.1) * Math.cos(z * 0.9 - t * 0.8);
      const pulse = Math.sin(dist * 1.6 - t * 2.2);
      // Keep bars low: this is a horizon under the headline, not a wall behind it.
      const h = 0.12 + Math.max(0, wave * 0.5 + pulse * 0.35 + 0.35) * 0.85;

      dummy.position.set(x, h / 2, z);
      dummy.scale.set(1, h, 1);
      dummy.updateMatrix();
      m.setMatrixAt(i, dummy.matrix);
    }
    m.instanceMatrix.needsUpdate = true;
  };

  useFrame(({ clock }) => {
    // Reduced motion still gets the shape, just frozen at a pleasing moment.
    write(animate ? clock.elapsedTime : 2.4);
  });

  return (
    <instancedMesh
      ref={mesh}
      args={[undefined, undefined, COUNT]}
      frustumCulled={false}
    >
      <boxGeometry args={[0.2, 1, 0.2]} />
      <meshStandardMaterial
        color="#22c55e"
        emissive="#22c55e"
        emissiveIntensity={0.35}
        roughness={0.45}
        metalness={0.1}
      />
    </instancedMesh>
  );
}

export default function PulseField() {
  const reduced = useReducedMotion();

  return (
    <Canvas
      // Cap DPR: on a 3x phone screen the extra pixels buy nothing here.
      dpr={[1, 1.5]}
      // A still frame needs no render loop at all.
      frameloop={reduced ? "demand" : "always"}
      // High and far, with a narrow lens: the field reads as a distant surface
      // rather than a wall the reader is standing inside.
      camera={{ position: [0, 5.5, 15], fov: 26 }}
      gl={{ antialias: true, alpha: true }}
      style={{ pointerEvents: "none" }}
      aria-hidden="true"
    >
      <ambientLight intensity={0.5} />
      <directionalLight position={[4, 9, 5]} intensity={1.1} />
      <pointLight position={[-6, 4, -4]} intensity={40} color="#38bdf8" />
      <Bars animate={!reduced} />
      {/* Dissolve the far rows into the page background — that's the horizon. */}
      <fog attach="fog" args={["#0f172a", 12, 24]} />
    </Canvas>
  );
}
