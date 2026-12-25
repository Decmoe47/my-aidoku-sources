# Komiic for Aidoku

独立的 Komiic 图源，适用于 Aidoku 0.7.1 及以上版本。

## 安装与更新

在 Aidoku 的「设置 → 图源列表」添加以下地址。

```text
https://raw.githubusercontent.com/Decmoe47/aidoku-komiic/gh-pages/index.min.json
```

[订阅文件及安装包所在分支](https://github.com/Decmoe47/aidoku-komiic/tree/gh-pages) · [备用订阅地址](https://decmoe47.github.io/aidoku-komiic/index.min.json) · [下载 v5 安装包](https://decmoe47.github.io/aidoku-komiic/sources/zh.komiic-v5.aix)

基于 [Aidoku-Community/sources 的 Komiic 源](https://github.com/Aidoku-Community/sources/tree/e05c8c949c6adc7a13423f060d13aafd317ca0b1/sources/zh.komiic) 增改了以下几点：

1. 增加了 `komiic.cc` 与 `komiic.com` 的源切换功能。
2. 内嵌浏览器现在可以正常打开Komiic的网页。
3. 章节现在会显示更新日期。

## 构建

GitHub Actions 在 `main` 更新时编译 WASM，生成 `.aix` 和图源列表，再发布到 GitHub Pages 和仓库的 `gh-pages` 分支。本地可以使用相同版本的 Aidoku CLI 构建。

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --git https://github.com/Aidoku/aidoku-rs.git --rev ae6485e3c14ecd1fd5497d170eae884c68d04a87 aidoku-cli
aidoku package
aidoku verify package.aix
aidoku build package.aix --name "Komiic 漫画"
```
