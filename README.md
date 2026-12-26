# My Aidoku Sources

个人维护的 Aidoku 图源仓库。

## 添加订阅

在 Aidoku 中添加以下索引地址：

`https://raw.githubusercontent.com/Decmoe47/my-aidoku-sources/main/dist/index.min.json`

## 图源

- `ja.soraraw` — Soraraw v11，基于 [Aidoku Community v10](https://github.com/Aidoku-Community/sources/tree/e736b4e3d2ee4f6a64ec24b83d2f830bb7afd1a8/sources/ja.soraraw) 修改，先加载首页再请求榜单，保留社区版的搜索和章节处理。需要 Aidoku 0.9.0 或更高版本。
- `ja.rawfree` — Raw FREE v12，默认使用 `https://rawfree.mobi`，保留 Genre 筛选及 WordPress AJAX 图片解码。
- `zh.komiic` — Komiic v5，沿用原项目实现和许可。

图源源码位于 `sources/`。main 分支更新后，GitHub Actions 会构建、验证并生成 `dist/` 订阅文件。
