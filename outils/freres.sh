#!/usr/bin/env bash
# Pose dans `freres/` une copie de chaque dépôt frère à la révision épinglée
# dans `systeme/epinglage.toml` (par `git archive` : rien n'est écrit dans le
# dépôt frère, et son arbre de travail, que d'autres modifient, n'est pas lu).
# L'assemblage ne compile que ces copies. À relancer après chaque changement
# d'épinglage ; une copie déjà à la bonne révision est gardée.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
pins="$root/systeme/epinglage.toml"
mkdir -p "$root/freres"
while IFS= read -r line; do
  line=${line%%#*}
  [[ $line =~ ^[[:space:]]*([a-z]+)[[:space:]]*=[[:space:]]*\"([0-9a-f]{40})\" ]] || continue
  name=${BASH_REMATCH[1]}
  rev=${BASH_REMATCH[2]}
  source="$root/../$name"
  copy="$root/freres/$name"
  # Une copie n'est gardée que complète : à sa révision, avec le Basalte
  # (Quartz, Ardoise) et le Quartz (Ardoise) qu'elle épingle. Une copie
  # posée par un `freres.sh` plus ancien, sans eux, est refaite.
  complete=yes
  if [[ ($name == quartz || $name == ardoise) && -f $copy/basalte.rev && ! -f $copy/target/basalte/Cargo.toml ]]; then
    complete=no
  fi
  if [[ $name == ardoise && -f $copy/quartz.rev && ! -f $copy/target/quartz/crates/quartz-wire/Cargo.toml ]]; then
    complete=no
  fi
  if [[ $complete == yes && -f $copy/.revision && ! -L $copy/.revision && $(head -c 64 "$copy/.revision") == "$rev" ]]; then
    echo "$name : déjà à $rev"
    continue
  fi
  git -C "$source" cat-file -e "$rev^{commit}" || {
    echo "$name : révision $rev absente de $source" >&2
    exit 1
  }
  rm -rf "$copy"
  mkdir -p "$copy"
  git -C "$source" archive --format=tar "$rev" | tar -x -C "$copy"
  # Les services de Quartz et d'Ardoise se construisent contre le Basalte
  # que chacun a épinglé lui-même (`basalte.rev`), attendu sous son
  # `target/basalte`.
  if [[ ($name == quartz || $name == ardoise) && -f $copy/basalte.rev && ! -L $copy/basalte.rev ]]; then
    own=$(head -c 40 "$copy/basalte.rev")
    [[ $own =~ ^[0-9a-f]{40}$ ]] || { echo "$name : basalte.rev illisible" >&2; exit 1; }
    mkdir -p "$copy/target/basalte"
    git -C "$root/../basalte" archive --format=tar "$own" | tar -x -C "$copy/target/basalte"
    echo "$name : son Basalte copié à $own"
  fi
  # Les services d'Ardoise prennent `quartz-wire` (le protocole des blocs)
  # dans le Quartz qu'Ardoise a épinglé (`quartz.rev`), sous son
  # `target/quartz`, lui-même construit contre le même Basalte.
  if [[ $name == ardoise && -f $copy/quartz.rev && ! -L $copy/quartz.rev ]]; then
    own=$(head -c 40 "$copy/quartz.rev")
    [[ $own =~ ^[0-9a-f]{40}$ ]] || { echo "$name : quartz.rev illisible" >&2; exit 1; }
    mkdir -p "$copy/target/quartz"
    git -C "$root/../quartz" archive --format=tar "$own" | tar -x -C "$copy/target/quartz"
    mkdir -p "$copy/target/quartz/target"
    ln -sfn ../../basalte "$copy/target/quartz/target/basalte"
    echo "$name : son Quartz copié à $own"
  fi
  printf '%s' "$rev" >"$copy/.revision"
  echo "$name : copié à $rev"
done <"$pins"
