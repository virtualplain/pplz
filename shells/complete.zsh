_pplz_complete() {
    local -a prior candidates
    local item kind
    if (( CURRENT > 2 )); then
        prior=("${(@)words[2,CURRENT-1]}")
    fi
    for item in "${(@f)$(command pplz __complete "${prior[@]}")}"; do
        case "$item" in
            @files|@dirs) kind=$item ;;
            ?*) candidates+=("$item") ;;
        esac
    done
    (( ${#candidates} )) && compadd -- "${candidates[@]}"
    case "$kind" in
        @files) _files ;;
        @dirs) _files -/ ;;
    esac
    return 0
}
if (( ! $+functions[compdef] )); then
    autoload -Uz compinit
    compinit -D -i
fi
compdef _pplz_complete pplz
