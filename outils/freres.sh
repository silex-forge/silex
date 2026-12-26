#!/usr/bin/env bash
# Pose dans `freres/` une copie de chaque dépôt frère à la révision épinglée
# dans `dependances.toml` (par `git archive` : rien n'est écrit dans le
# dépôt frère, et son arbre de travail, que d'autres modifient, n'est pas lu).
# L'assemblage ne compile que ces copies. À relancer après chaque changement
# d'épinglage ; une copie déjà à la bonne révision est gardée.
# Prend aussi le shell de Terminal (outils/shell.sh).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
pins="$root/dependances.toml"
mkdir -p "$root/freres"
# Les tables `[[dependance]]` du manifeste (format de Grès 0.5.0) : `nom`,
# `sha`, puis `chemins` ; seules celles dont les chemins nomment ce script
# sont des copies de `freres/` (Grès, pris par Cargo, n'en est pas).
entries=()
name= rev=
while IFS= read -r line; do
  if [[ $line == '[[dependance]]' ]]; then name= rev=; fi
  if [[ $line =~ ^nom[[:space:]]*=[[:space:]]*\"([a-z0-9._-]+)\" ]]; then name=${BASH_REMATCH[1]}; fi
  if [[ $line =~ ^sha[[:space:]]*=[[:space:]]*\"([0-9a-f]{40})\" ]]; then rev=${BASH_REMATCH[1]}; fi
  if [[ $line =~ ^chemins[[:space:]]*= && $line == *'"outils/freres.sh"'* && -n $name && -n $rev ]]; then
    entries+=("$name $rev")
  fi
done <"$pins"
[[ ${#entries[@]} -gt 0 ]] || { echo "aucun frère dans $pins" >&2; exit 1; }
for entry in "${entries[@]}"; do
  name=${entry%% *}
  rev=${entry#* }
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
  if [[ $name == opale && -f $copy/quartz.rev && ! -f $copy/target/quartz/target/basalte/Cargo.toml ]]; then
    complete=no
  fi
  # La marque ne suffit pas : chaque fichier suivi de la copie est comparé
  # aux objets Git de la révision, par `git` dans un index à part (rien
  # n'est écrit dans le dépôt frère ; même jugement que xtask, pins::differs).
  if [[ $complete == yes && -f $copy/.revision && ! -L $copy/.revision && $(head -c 64 "$copy/.revision") == "$rev" ]]; then
    index="$root/target/silex/pins/$name.index"
    mkdir -p "$(dirname "$index")"
    rm -f "$index"
    same=no
    if GIT_INDEX_FILE=$index GIT_OPTIONAL_LOCKS=0 git -C "$source" --work-tree="$copy" read-tree "$rev^{tree}"; then
      GIT_INDEX_FILE=$index GIT_OPTIONAL_LOCKS=0 git -C "$source" --work-tree="$copy" update-index -q --refresh || true
      if GIT_INDEX_FILE=$index GIT_OPTIONAL_LOCKS=0 git -C "$source" --work-tree="$copy" diff-files --quiet; then
        same=yes
      fi
    fi
    rm -f "$index"
    if [[ $same == yes ]]; then
      echo "$name : déjà à $rev, contenu relu"
      continue
    fi
    echo "$name : la copie diffère de $rev, refaite"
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
  # `opaled` se construit contre le Quartz qu'Opale a épinglé (`quartz.rev`),
  # sous son `target/quartz`, et contre le Basalte de ce Quartz, dessous.
  if [[ $name == opale ]]; then
    own=$(tr -d '[:space:]' <"$copy/quartz.rev")
    [[ $own =~ ^[0-9a-f]{40}$ ]] || { echo "$name : quartz.rev illisible" >&2; exit 1; }
    mkdir -p "$copy/target/quartz"
    git -C "$root/../quartz" archive --format=tar "$own" | tar -x -C "$copy/target/quartz"
    base=$(tr -d '[:space:]' <"$copy/target/quartz/basalte.rev")
    [[ $base =~ ^[0-9a-f]{40}$ ]] || { echo "$name : basalte.rev illisible" >&2; exit 1; }
    mkdir -p "$copy/target/quartz/target/basalte"
    git -C "$root/../basalte" archive --format=tar "$base" | tar -x -C "$copy/target/quartz/target/basalte"
    echo "$name : son Quartz copié à $own, son Basalte à $base"
  fi
  printf '%s' "$rev" >"$copy/.revision"
  echo "$name : copié à $rev"
done
# Le shell de Terminal, publié tout fait.
"$root/outils/shell.sh"
