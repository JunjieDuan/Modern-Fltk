"""Alert 警告提示横幅组件示例：展示 info / success / warning / danger 四种语义横幅。

运行方式：
  python -m examples.components.alert
"""

from __future__ import annotations

from modernfltk import Alert, App, Flex, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Alert 警告提示横幅", width=620, height=340) as win:
        with Flex.column(padding=20, gap=10, fill=True):
            Alert("版本更新提示 (info)", "系统将于今晚 02:00 进行无感滚动升级。", variant="info")
            Alert("备份校验完成 (success)", "全部 128 个增量数据分片哈希值比对一致。", variant="success")
            Alert("磁盘容量预警 (warning)", "日志挂载点剩余空间不足 18%，建议清理归档。", variant="warning")
            Alert("连接中断告警 (danger)", "无法连接从库节点 10.0.8.14:5432，已切换只读保护。", variant="danger")
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
