# shellcheck shell=bash
sha256_of() {
  local out
  if command -v sha256sum >/dev/null; then
    out="$(sha256sum "$1")" || return
  else
    out="$(shasum -a 256 "$1")" || return
  fi
  echo "${out%% *}"
}

fetch_pinned() {
  local tool=$1 version=$2 url=$3 sum=$4 member=${5:-$1} me
  me="$(basename "$0" .sh)"
  local dir="${XDG_CACHE_HOME:-${HOME}/.cache}/${tool}-${version}"
  if [[ -x "${dir}/${tool}" ]]; then
    echo "${dir}/${tool}"
    return
  fi
  mkdir -p "${dir}" || return 2
  local part
  part="$(mktemp -d "${dir}/.part.XXXXXX")" || return 2
  local download="${part}/${url##*/}"
  echo "${me}: fetching ${tool} ${version} (${url##*/})" >&2
  if ! curl --proto =https --tlsv1.2 -fsSL -o "${download}" "${url}"; then
    rm -rf "${part}"
    return 2
  fi
  local got
  got="$(sha256_of "${download}")" || got=""
  if [[ "${got}" != "${sum}" ]]; then
    echo "${me}: ${download} does not match its pinned sha256" >&2
    rm -rf "${part}"
    return 2
  fi
  if ! {
    case "${download}" in
      *.tar.gz) tar -xzOf "${download}" "${member}" ;;
      *.zip) unzip -p "${download}" "${member}" ;;
      *.gz) gunzip -c "${download}" ;;
      *) cat "${download}" ;;
    esac >"${part}/.bin" && chmod +x "${part}/.bin" && mv -f "${part}/.bin" "${dir}/${tool}"
  }; then
    rm -rf "${part}"
    return 2
  fi
  rm -rf "${part}"
  echo "${dir}/${tool}"
}
