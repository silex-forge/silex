#!/usr/bin/env bash
# Vérifie `dependances.toml` par l'outil de Grès, `gres-dependances verifier` :
# chaque dépendance git des `Cargo.toml` déclarée à son SHA, le `Cargo.lock`
# à ce SHA, chaque chemin déclaré présent, licences compatibles.
#
# L'outil est pris dans le dépôt Grès voisin (`../gres`), à la révision de sa
# version 0.5.0 ci-dessous, par `git archive` (rien n'est écrit dans le dépôt
# Grès), et construit sous `target/silex/gres` (hors ligne : l'outil n'a pas
# de dépendance). Ce n'est pas la révision de Grès que l'assemblage compile
# (déclarée dans le manifeste) : le manifeste refuse deux tables d'une même URL.
#
# Ce que l'outil ne couvre pas, et qui reste à `outils/freres.sh` et à
# `cargo xtask` : le contenu des copies de `freres/` (relu contre les objets
# Git), les copies imbriquées (le Basalte de Quartz et d'Ardoise, le Quartz
# d'Ardoise), le protocole des blocs des deux Quartz, et l'état de
# publication de chaque frère (table des révisions).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
tool_rev=bac927d5aa0e3335861ac79e4ec7e2c8cf95ac96 # Grès 0.5.2 (signale aussi un amont pris par étiquette et par révision)
source="$root/../gres"
work="$root/target/silex/gres"
bin="$work/target/release/gres-dependances"
if [[ ! -x $bin || ! -f $work/.revision || $(head -c 40 "$work/.revision") != "$tool_rev" ]]; then
  git -C "$source" cat-file -e "$tool_rev^{commit}" || {
    echo "gres : révision $tool_rev absente de $source" >&2
    exit 1
  }
  rm -rf "$work"
  mkdir -p "$work"
  git -C "$source" archive --format=tar "$tool_rev" | tar -x -C "$work"
  cargo build --quiet --offline --release --manifest-path "$work/Cargo.toml" -p gres-dependances
  printf '%s' "$tool_rev" >"$work/.revision"
fi
"$bin" verifier --depot "$root"
