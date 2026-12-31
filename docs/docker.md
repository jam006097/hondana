# Docker の中で開発する（Mac）

決めた理由は [ADR-0010](adr/0010-develop-in-docker.md)。登録やログインは要らない。

## 初回
```sh
brew install colima docker docker-buildx
mkdir -p ~/.docker/cli-plugins
ln -sfn "$(brew --prefix)/opt/docker-buildx/bin/docker-buildx" ~/.docker/cli-plugins/docker-buildx
colima start --cpu 6 --memory 8 --disk 60 --vm-type vz --mount-type virtiofs --mount ~/work/hondana:w --ssh-config=false
bash scripts/install-hooks.sh
```
2回目からは `colima start` だけ（設定は残る）。使い終わったら `colima stop`。

## 使い方
```sh
bash scripts/verify.sh                              # 全部のテスト（自動で Docker の中で動く）
bash scripts/docker.sh                              # Docker の中のシェルに入る
bash scripts/docker.sh cargo test -p hondana-domain # 1つだけ実行する
```
- `docker/Dockerfile` を変えると、次の実行で自動的に作り直される。
- TypeScript の道具（`node_modules`）は Docker の中の `hondana-node` に置き、Mac のフォルダには入れない。`package-lock.json` が変わると自動で入れ直す。
- 作業フォルダは Mac と同じものが見える。編集はどちらからでもよい。
- `git commit` は Mac で打ってよい（検査は Docker の中で動く）。push は Mac で行う。

## Mac で直接動かすもの
デスクトップ版の起動・署名と版作り・公開。手順は [desktop.md](desktop.md)。
