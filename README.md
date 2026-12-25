# My Aidoku Sources

个人维护的 Aidoku 图源仓库。

## 添加订阅

在 Aidoku 中添加以下索引地址：

`https://raw.githubusercontent.com/Decmoe47/my-aidoku-sources/main/dist/index.min.json`

## 图源

- `ja.soraraw` — SoraRaw，提供站点域名和 B/T 图片节点设置。
- `ja.rawfree` — Raw FREE v12，默认使用 `https://rawfree.mobi`，保留 Genre 筛选及 WordPress AJAX 图片解码。
- `zh.komiic` — Komiic v5，沿用原项目实现和许可。

图源源码位于 `sources/`。main 分支更新后，GitHub Actions 会构建、验证并生成 `dist/` 订阅文件。
