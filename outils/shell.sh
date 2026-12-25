#!/usr/bin/env bash
# Pose dans `freres/nacre/` le shell de Terminal, publié tout fait par son
# dépôt, et les licences des bibliothèques qu'il lie. Adresses (`# binaire :`,
# `# licences :`) et empreintes SHA-256 (`# empreinte :`, `# empreinte des
# licences :`) sont celles de la table `nacre` de `dependances.toml`. Un
# fichier d'une autre empreinte est refusé et n'est pas posé ; celui qui est
# déjà là avec la bonne est gardé, sans réseau. Lancé par `outils/freres.sh` ;
# `cargo xtask` relit les empreintes avant de s'en servir.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
pins="$root/dependances.toml"
dir="$root/freres/nacre"

pinned() { sed -n "s/^# $1 : //p" "$pins"; }
good() { [[ -f $1 && ! -L $1 ]] && printf '%s  %s\n' "$2" "$1" | sha256sum -c --status; }

# fetch <fichier> <ligne de l'adresse> <ligne de l'empreinte>
fetch() {
  local name=$1 url sum part
  url=$(pinned "$2")
  sum=$(pinned "$3")
  [[ $url =~ ^https://[^[:space:]]+$ && $sum =~ ^[0-9a-f]{64}$ ]] || {
    echo "$name : une ligne « # $2 » et une « # $3 » attendues dans $pins" >&2
    exit 1
  }
  if good "$dir/$name" "$sum"; then
    echo "$name : déjà là, empreinte relue"
    return
  fi
  part="$dir/$name.partiel"
  rm -f "$part"
  curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
    --retry 3 --max-time 300 --max-filesize 16777216 --output "$part" "$url"
  good "$part" "$sum" || {
    echo "$name : empreinte $(sha256sum "$part" | cut -d' ' -f1), $sum attendue ($url) : refusé" >&2
    rm -f "$part"
    exit 1
  }
  mv -f "$part" "$dir/$name"
  echo "$name : pris à $url, empreinte vérifiée"
}

mkdir -p "$dir"
fetch nacre binaire empreinte
fetch LICENCES-TIERCES.txt licences 'empreinte des licences'
