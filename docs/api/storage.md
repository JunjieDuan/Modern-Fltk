# `AppStorage` 本地原子键值存储

将 JSON 可序列化配置（布尔、数值、字符串、列表、嵌套字典）持久化保存在操作系统标准用户配置目录下，采用临时文件原子替换机制防止异常断电损坏配置。

---

## 构造函数

```python
AppStorage(app_id: str, custom_path: str | None = None)
```

- `app_id`：应用唯一目录名（如 `"com.acme.workbench"`），默认存储于 `%APPDATA%/<app_id>/settings.json`（Windows）、`~/Library/Application Support/<app_id>/settings.json`（macOS）或 `$XDG_CONFIG_HOME/<app_id>/settings.json`（Linux）。
- `custom_path`：可选显式指定 JSON 文件完整路径（常用于便携版程序或隔离测试）。

---

## 方法与属性

| 方法 / 属性 | 返回值 | 说明 |
| :--- | :--- | :--- |
| `.get(key: str, default: Any = None)` | `Any` | 读取配置项，不存在时返回 `default` |
| `.set(key: str, value: Any, auto_save: bool = True)` | `AppStorage` | 写入配置项，默认立即原子落盘 |
| `.delete(key: str, auto_save: bool = True)` | `bool` | 删除指定键，返回该键原本是否存在 |
| `.has(key: str)` | `bool` | 判断键是否存在 |
| `.keys()` | `list[str]` | 返回当前存储的所有键名 |
| `.clear(auto_save: bool = True)` | `AppStorage` | 清空所有键值 |
| `.save()` | `None` | 当使用 `auto_save=False` 批量写入后，手动触发一次落盘 |
| `.path` *(只读属性)* | `str` | 当前底层 JSON 文件的绝对路径 |
