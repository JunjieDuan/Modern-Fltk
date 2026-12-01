# 安装与环境配置

`ModernFltk` 采用 Python `abi3-py310` 稳定二进制接口构建，单次编译产物无缝支持 **Python 3.10、3.11、3.12、3.13+**，跨 Windows 10/11、macOS 12+ 与主流 Linux 发行版运行。

---

## 1. 环境前置依赖

=== "Windows"

    - Python `>= 3.10`
    - 若从源码编译：需安装 [Rustup](https://rustup.rs/)（Stable MSVC 工具链）及 Visual Studio Build Tools（勾选 C++ 桌面开发与 CMake）。

=== "Ubuntu / Debian Linux"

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

## 2. 从源码构建安装

```bash
git clone https://github.com/JunjieDuan/Modern-Fltk.git
cd Modern-Fltk

python -m venv .venv
```

=== "Windows PowerShell"

    ```powershell
    .\.venv\Scripts\Activate.ps1
    python -m pip install --upgrade pip
    python -m pip install "maturin>=1.7,<2.0" -e ".[dev,docs]"
    maturin develop --release
    ```

=== "macOS / Linux"

    ```bash
    source .venv/bin/activate
    python -m pip install --upgrade pip
    python -m pip install "maturin>=1.7,<2.0" -e ".[dev,docs]"
    maturin develop --release
    ```

---

## 3. 构建离线分发 Wheel 包

```bash
maturin build --release --out dist
pip install dist/modernfltk-0.1.0-cp310-abi3-*.whl
```

---

## 4. 验证安装

```bash
# 运行单个组件独立示例（如 Button 按钮）
python -m examples.components.button

# 运行静态类型与自动化测试
python -m mypy --strict examples tests
python -m pytest -v
```
