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
  if [[ -f $copy/.revision && ! -L $copy/.revision && $(head -c 64 "$copy/.revision") == "$rev" ]]; then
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
  printf '%s' "$rev" >"$copy/.revision"
  echo "$name : copié à $rev"
done <"$pins"
