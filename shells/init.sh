# Keep two private stacks in the calling shell, including across repeated init.
if [ -z "${_pplz_history_ready-}" ]; then
    _pplz_back=("")
    _pplz_forward=("")
    _pplz_history_ready=1
fi
pplz() {
    case "${1-}" in
        go|cd) ;;
        '') if [ "$#" -ne 0 ] || ! [ -t 0 ] || ! [ -t 1 ] || ! [ -t 2 ]; then
                command pplz "$@"; return $?
            fi ;;
        @DIRECT@|-*) command pplz "$@"; return $? ;;
        *) if ! command pplz __folder_alias "$@"; then
                command pplz "$@"; return $?
            fi ;;
    esac
    local reply old="$PWD" dest
    # Keep normal output on fd 4. Only the navigation result enters the pipe.
    { reply=$(command pplz __shell "${_pplz_back[@]: -1}" "${_pplz_forward[@]: -1}" "$@" 3>&1 1>&4) || return $?; } 4>&1
    case "$reply" in
        '') return 0 ;;
        [BFN]/*) dest=${reply#?} ;;
        *) return 1 ;;
    esac
    builtin cd -- "$dest" || return $?
    case "$reply" in
        B*) _pplz_back=("${_pplz_back[@]:0:${#_pplz_back[@]}-1}")
            _pplz_forward+=("$old") ;;
        F*) _pplz_forward=("${_pplz_forward[@]:0:${#_pplz_forward[@]}-1}")
            _pplz_back+=("$old") ;;
        N*) if [ "$PWD" != "$old" ]; then
                _pplz_back+=("$old")
                _pplz_forward=("")
            fi ;;
    esac
    return 0
}
