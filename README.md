# Mark UI

面向 ZMark 和 Rclash 的 Rust 桌面组件库，基于 GPUI 0.3.16。使用 `cargo run --locked --manifest-path gallery/Cargo.toml` 打开交互示例，切换深浅色、减少动态效果和同步偏好。示例状态只保存在内存中。

## 接入

```toml
[dependencies]
mark-ui = { git = "https://github.com/2716190547/mark-ui.git", tag = "v0.1.0" }
```

应用实现 [Theme](src/lib.rs)，将现有主题映射到文字、背景、强调色、危险色、分隔线和阴影。完整示例见 [Gallery](gallery/src/main.rs)。将窗口默认 rem 设为 tokens::BASE_REM_SIZE，跟随用户缩放。图标控件需要宿主注册 gpui-kit-assets 的 AllAssets。为每个交互控件提供稳定且唯一的 ID，避免列表更新时丢失动画状态。

| 模块 | 内容 |
| --- | --- |
| [controls](src/controls.rs) | 设置分区、分组、设置行、帮助文字、卡片、标签、主次与危险按钮、文字和描边按钮、文字或图标分段控件、开关与等待态、单选列表、复选框、快捷键、输入框外层、进度条、空状态 |
| [tokens](src/tokens.rs) | 28px 控件高度，6px 控件圆角，10px 卡片圆角，16px 卡片边距，13px 标签和 12px 正文 |
| [motion](src/motion.rs) | 折叠展开、宽高过渡、颜色插值、加载与脉冲动效，支持减少动态效果 |
| [slide_thumb](src/slide_thumb.rs) | 等分、横向固定宽度、纵向固定高度的滑块定位 |
| [tooltip](src/tooltip.rs) | 主题化悬浮提示与可选副标题 |

控件采用受控模式。宿主负责状态、翻译、持久化和异步确认。field 接受现有输入元素并管理焦点与错误样式，编辑逻辑和输入法由宿主提供。

## 来源与验证

从 ZMark 的设置控件、滑块、悬浮提示和动效演进，合并 Rclash 的等待态、可缩放布局、卡片层次与主题接口。保留原 MIT / Apache-2.0 许可。业务模型与系统服务留在各自应用。

提交前运行 `cargo fmt --check`、`cargo test --locked` 和 `cargo check --locked --manifest-path gallery/Cargo.toml`。版本独立于宿主，标签使用 vMAJOR.MINOR.PATCH。
