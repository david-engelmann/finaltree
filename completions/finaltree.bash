# bash completion for finaltree
_finaltree_completions() {
    local cur prev cmd
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    cmd="${COMP_WORDS[1]}"
    if [[ ${COMP_CWORD} -eq 1 ]]; then
        if [[ "$cur" == -* ]]; then
            COMPREPLY=( $(compgen -W "-h --help" -- "$cur") )
        else
            COMPREPLY=( $(compgen -W "fingerprint stamp verify" -- "$cur") )
        fi
        return 0
    fi
    if [[ "$prev" == "--generated" ]]; then
        return 0
    fi
    if [[ "$cur" == -* ]]; then
        case "$cmd" in
            stamp)
                COMPREPLY=( $(compgen -W "--generated --log -h --help" -- "$cur") )
                ;;
            fingerprint|verify)
                COMPREPLY=( $(compgen -W "--generated -h --help" -- "$cur") )
                ;;
            *)
                COMPREPLY=( $(compgen -W "-h --help" -- "$cur") )
                ;;
        esac
        return 0
    fi
    local IFS=$'\n'
    COMPREPLY=( $(compgen -f -- "$cur") )
}
complete -o filenames -F _finaltree_completions finaltree
