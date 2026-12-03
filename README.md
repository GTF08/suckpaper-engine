# Suck Engine

A lightweight, modular 3D engine and real-time scene editor built from scratch in **Rust** using **`wgpu`** and **`egui`**.

Designed with a clean separation between runtime rendering, asset serialization, and the editor UI.

---

## ✨ Features

### 🎨 Rendering (`wgpu`)
* **Multi-Pass Pipeline:** Modular rendering architecture featuring `OpaquePass`, `SkyPass` (procedural atmosphere, dynamic horizon, and sun disc), and `GridPass`.
* **Material & Shader System:** Custom `.wgsl` shaders paired with `.shader` metadata (`BlendMode::Opaque` / `Translucent`, dynamic texture slots, and uniform properties).
* **Hot-Reloading:** Automatic shader recompilation and texture reloading on disk changes without restarting the editor, complete with graceful pink error-shader fallback on WGSL compilation errors.
* **GPU Resource Caching:** Generation/revision-based synchronization between shaders, materials, and `Texture2DArray` bind groups.

### 🌲 Scene & Components
* **Hierarchical Scene Graph:** Parent-child `SceneNode` tree with dirty-flag world transform propagation (`glam`).
* **Component System:** Extensible node components including `CameraComponent`, `DirectionalLightComponent`, and `ProceduralMeshComponent` (real-time Value Noise terrain generation).
* **Custom Derive Reflection (`suck_engine_derive`):** Automatic `#[derive(Inspect)]` procedural macro generating `egui` inspector widgets directly from Rust structs and enums.

### 📁 Project & Asset Management
* **Centralized Project FS:** Unified file/folder management (`Project`) decoupled from in-memory `AssetStorage` via persistent `AssetId<T>` handles (`RON` serialization).
* **Content Browser:** In-editor asset explorer supporting folder navigation, inline renaming (`F2`), deletion (`Delete`), external file importing, and drag-and-drop file/directory organization.
* **Live File Watcher:** Background filesystem monitoring (`notify`) for instant synchronization with external editors (e.g., VS Code).

---

## 🏗️ Architecture

```text
suck_engine/
├── src/
│   ├── assets/          # Pure RAM asset storage, AssetId<T>, AssetRef<T>, Shader/Material/Texture definitions
│   ├── components/      # Scene node components & RenderableMesh abstraction
│   ├── editor/          # egui panels (Viewport, Hierarchy, Inspector, Content Browser) & camera controller
│   ├── project/         # Disk ownership, path mapping, RON scene/asset persistence, FileWatcher
│   ├── renderer/        # wgpu SceneRenderer, FrameContext, GpuStorage, Opaque/Sky/Grid passes
│   ├── scene/           # Scene graph & transform hierarchy
│   └── shaders/         # Built-in WGSL shaders (default, terrain, sky, grid)
└── suck_engine_derive/  # Procedural macro for automatic Inspector UI generation
```

---

## 🚀 Getting Started

### Prerequisites
* **Rust** (Edition 2021 / 1.79+)
* A GPU supporting **Vulkan**, **DirectX 12**, or **Metal**

### Build & Run
```bash
git clone <your-repo-url>
cd suck_engine
cargo run --release
```

---

## ⌨️ Editor Controls

| Action | Shortcut / Input |
| :--- | :--- |
| **Orbit / Look Camera** | Right Mouse Button + Drag (in Viewport) |
| **Fly Camera** | Right Mouse Button + `W A S D` / `Q E` |
| **Open Folder / Shader** | Double-click in Content Browser |
| **Rename Asset / Folder** | Select + `F2` or Right-click -> `Rename` |
| **Delete Asset / Folder** | Select + `Delete` or Right-click -> `Delete` |
| **Move Asset / Folder** | Drag & drop onto target folder or `<- Up` |

---

## 🛠️ Tech Stack
* **Graphics:** [`wgpu`](https://github.com)
* **Editor UI:** [`egui`](https://github.com) / `eframe`
* **Math:** [`glam`](https://github.com)
* **Serialization:** [`serde`](https://serde.rs) + [`ron`](https://github.com)
* **Filesystem Watching:** [`notify`](https://github.com)