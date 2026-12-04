# BrainSprout 🌱

An AI-powered, gamified, retention-first learning web application built with **Vue 3 (TypeScript)**, **Three.js**, and **Rust (Axum + SQLx + PostgreSQL)**.

> Looking to install and run BrainSprout? See the **[Setup Guide](setup.md)**.

---

## High-Level Game Mechanics

### 1. AI & Custom Quest Creation
Type any skill, subject, or exam—or upload your own notes and files—and Sprout generates a structured learning path organized into **Units** and **Levels**. You can also build or customize lessons manually in **Lesson Studio**, import/export **Unified JSON**, browse the **Library**, or join another learner's topic with a **Share Code**.

![BrainSprout Home Dashboard](docs/screenshots/home.png)

---

### 2. Winding Quest Path & Topic Progression
Each topic unfolds as a **2D Winding Quest Path** grouped by unit. Completing levels awards **1–3 Stars**, **Topic XP**, **Score**, and **Island Resources** (**Wood**, **Stone**, and **Shields**) used in the 3D Island mode. A floating **Sprout AI Tutor** is available throughout the path for context-aware help.

![Winding Quest Path](docs/screenshots/quest-path.png)

---

### 3. Concept Cards, Interactive Drills & Cozy/Challenge Modes
Levels interleave bite-sized **Concept Cards** (with key takeaways, memory hooks, and code/content blocks) with **6 interactive exercise types**:
- **Multiple Choice**
- **Fill in the Blank**
- **Match Pairs**
- **Order Sequence**
- **True / False Spot**
- **Guided Activity** (with confidence check)

Choose between **Cozy Mode** (stress-free practice without losing hearts) and **Challenge Mode** (5-heart limit with higher stakes). Answering consecutively builds your **Combo** for bonus **XP**, **Gems**, and **Stars**, while missed questions are automatically queued into **Spaced-Repetition Mistake Review** until mastered.

![Concept Card](docs/screenshots/level-concept.png)

![Interactive Exercise](docs/screenshots/level-exercise.png)

---

### 4. 3D Archipelago & Island Building
Switch anytime between the **Quest Path** and the **3D Archipelago**. Every topic becomes its own **3D Island** with a distinct biome (such as Meadow, Alpine, or Autumn). Spend the **Wood**, **Stone**, and **Shields** earned from completing levels to upgrade unit buildings, place landmarks and nature decorations, and clear or ward off **Review Fog** with **Fog Shields**.

![3D Archipelago](docs/screenshots/archipelago-3d.png)

![3D Topic Island](docs/screenshots/island-3d.png)

---

## Setup & Local Development

For database configuration, Docker Compose deployment, and local Rust/Vite development instructions, see **[setup.md](setup.md)**.
