function __pplz_complete
    set -l words (commandline -opc)
    for item in (command pplz __complete $words[2..-1])
        switch "$item"
            case '@dirs'
                __fish_complete_directories (commandline -ct)
            case '@files'
                __fish_complete_path (commandline -ct)
            case '*'
                printf '%s\n' "$item"
        end
    end
end
complete -c pplz -f -a '(__pplz_complete)'
