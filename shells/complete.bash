_pplz_complete() {
    local cur="${COMP_WORDS[COMP_CWORD]}" candidate kind= path
    COMPREPLY=()
    while IFS= read -r candidate; do
        case "$candidate" in
            @files) kind=-f ;;
            @dirs) kind=-d ;;
            "$cur"*) COMPREPLY+=("$candidate") ;;
        esac
    done < <(command pplz __complete "${COMP_WORDS[@]:1:COMP_CWORD-1}")
    if [[ -n $kind ]]; then
        while IFS= read -r path; do
            COMPREPLY+=("$path")
        done < <(compgen "$kind" -- "$cur")
    fi
    return 0
}
complete -o filenames -F _pplz_complete pplz
