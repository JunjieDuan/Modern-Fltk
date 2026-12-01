# Dialog 原生系统对话框

一键唤起操作系统原生信息框、确认框与文件/目录选取框的静态工具类。

---

## 何时使用

- 无需自定义布局的快速二次确认弹窗或独立唤起原生文件对话框。

---

## 运行效果预览

![Dialog 原生系统对话框](../../assets/screenshots/components/dialog.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.dialog`
- **独立源码**：[`examples/components/dialog.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/dialog.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Dialog, Flex, PrimaryButton, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Dialog 原生系统对话框", width=620, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Dialog 原生模态对话框").size(18).weight("bold")
                Spacer()
                result = Badge("等待调用", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("直接调用操作系统原生消息框与文件选取器（阻塞等待用户响应并返回强类型结果）：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    b_info = PrimaryButton("Dialog.info", icon="info")
                    b_conf = SecondaryButton("Dialog.confirm", icon="check")
                    b_file = Button("Dialog.open_file", variant="outline", icon="folder")

    b_info.on_click(lambda _e: Dialog.info("配置校验全部通过！", title="系统提示"))
    b_conf.on_click(
        lambda _e: result.set_text(
            "确认结果: True" if Dialog.confirm("是否立即重启网关服务？", title="二次确认") else "确认结果: False"
        )
    )
    b_file.on_click(
        lambda _e: result.set_text(f"选中文件: {Dialog.open_file(filter='*.py') or '已取消'}")
    )
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Dialog.info` | `Dialog.info(message: str, title: str = 'Information')` | `None` | 弹出原生信息提示模态框 |
| `Dialog.alert` | `Dialog.alert(message: str, title: str = 'Alert')` | `None` | 弹出原生警告模态框 |
| `Dialog.confirm` | `Dialog.confirm(message: str, title: str = 'Confirm', confirm_label: str \| None = None, cancel_label: str \| None = None)` | `bool` | 弹出原生确认/取消对话框并返回用户选择的布尔值 |
| `Dialog.open_file` | `Dialog.open_file(title: str = 'Open File', filter: str \| None = None, directory: str \| None = None)` | `str \| None` | 打开原生文件选取对话框并返回选中路径（取消返回 `None`） |
| `Dialog.save_file` | `Dialog.save_file(title: str = 'Save File', filter: str \| None = None, directory: str \| None = None)` | `str \| None` | 打开原生保存路径对话框并返回路径（取消返回 `None`） |
| `Dialog.choose_folder` | `Dialog.choose_folder(title: str = 'Choose Folder', directory: str \| None = None)` | `str \| None` | 打开原生文件夹选取对话框并返回目录路径（取消返回 `None`） |

