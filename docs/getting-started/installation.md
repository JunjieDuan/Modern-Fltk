# 环境安装与构建指南

`ModernFltk` 基于 `PyO3`（启用 `abi3-py310` 稳定 ABI）与 `maturin` 构建。单次编译出的二进制扩展模块即可直接兼容 **Python 3.10、3.11、3.12、3.13+**。

---

## 1. 系统环境要求

| 依赖项 | 版本要求 | 说明 |
| :--- | :--- | :--- |
| **Python** | `>= 3.10` | 启用 `abi3-py310` Stable ABI，跨 Python 次版本通用 |
| **Rust 工具链** | `>= 1.80` (Stable) | 仅从源码编译时需要；安装预编译 `.whl` 用户无需安装 Rust |
| **CMake & C++ 编译器** | 平台原生编译器 | Windows 需 Visual Studio Build Tools (MSVC)；macOS 需 Xcode Command Line Tools；Linux 需 GCC/Clang + X11/Pango 开发头 |
| **支持操作系统** | Windows 10/11、macOS 12+、Linux (X11/Wayland) | 全平台原生窗口句柄集成 |

=== "Windows"

    确保已安装：
    1. [Rustup](https://rustup.rs/)（默认 `x86_64-pc-windows-msvc`）
    2. Visual Studio 2022 Build Tools（勾选「使用 C++ 的桌面开发」与 CMake 组件）

=== "Ubuntu / Debian Linux"

    安装 FLTK 与系统托盘所需的轻量级系统开发头文件：

    ```bash
    sudo apt-get update
    sudo apt-get install -y \
      cmake build-essential pkg-config \
      libx11-dev libxext-dev libxft-dev libxinerama-dev \
      libxcursor-dev libxrender-dev libxfixes-dev \
      libpango1.0-dev libcairo2-dev libgtk-3-dev \
      libayatana-appindicator3-dev libgl1-mesa-dev libglu1-mesa-dev
    ```

=== "macOS"

    ```bash
    xcode-select --install
    brew install cmake
    ```

---

## 2. 从源码本地开发安装（推荐）

克隆仓库并在虚拟环境中通过 `maturin develop --release` 一键编译挂载原生扩展：

```bash
git clone https://github.com/JunjieDuan/Modern-Fltk.git
cd Modern-Fltk

# 创建并激活虚拟环境
python -m venv .venv
```

=== "Windows PowerShell"

    ```powershell
    .\.venv\Scripts\Activate.ps1
    python -m pip install --upgrade pip
    python -m pip install "maturin>=1.7,<2.0" -e ".[dev,docs]"

    # 编译 Rust 核心并将 _core.pyd 安装到 python/modernfltk/
    maturin develop --release
    ```

=== "macOS / Linux"

    ```bash
    source .venv/bin/activate
    python -m pip install --upgrade pip
    python -m pip install "maturin>=1.7,<2.0" -e ".[dev,docs]"

    # 编译 Rust 核心并将 _core.so 安装到 python/modernfltk/
    maturin develop --release
    ```

---

## 3. 构建可分发的预编译 Wheel 包

若要在其他没有安装 Rust 编译器的机器上部署，可直接构建标准 `.whl` 安装包：

```bash
maturin build --release --out dist
```

随后在目标机器上直接通过 `pip` 离线秒级安装：

```bash
pip install dist/modernfltk-0.1.0-cp310-abi3-*.whl
```

---

## 4. 验证安装与运行组件教学示例

运行内置测试套件与任意组件示例验证环境正常：

```bash
# 1. 验证严格类型存根
python -m mypy --strict examples tests

# 2. 运行自动化单元测试与像素级 GUI 测试
python -m pytest -v

# 3. 启动任意单个组件交互示例
python -m examples.components.buttons_and_actions

# 4. 启动企业级 CRUD 管理台旗舰演示
python -m examples.crud_manager
```

---

## 5. 本地预览与构建本 MkDocs 文档站

```bash
# 本地启动实时热重载文档服务器（默认访问 http://127.0.0.1:8000）
mkdocs serve

# 重新批量采集全部 22 张真实窗口截图到 docs/assets/screenshots/
python -m examples.components.capture_screenshots

# 执行严格静态构建校验（输出静态站点至 site/ 目录）
mkdocs build --strict
```
