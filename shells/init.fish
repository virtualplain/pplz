if not set -q _pplz_back
    set -g _pplz_back ''
    set -g _pplz_forward ''
end
function pplz
    if not set -q argv[1]
        if not isatty stdin; or not isatty stdout; or not isatty stderr
            command pplz
            return $status
        end
    else if contains -- "$argv[1]" go cd
        # These commands use the navigation channel.
    else if contains -- "$argv[1]" @DIRECT@; or string match -q -- '-*' "$argv[1]"; or not command pplz __folder_alias $argv
        command pplz $argv
        return $status
    end
    set -l reply
    begin
        set reply (command pplz __shell "$_pplz_back[-1]" "$_pplz_forward[-1]" $argv 3>&1 1>&4 | string collect)
        set -l result $pipestatus[1]
        if test $result -ne 0
            return $result
        end
    end 4>&1
    if not set -q reply[1]; or test -z "$reply"
        return 0
    end
    string match -rq '^[BFN]/' -- "$reply"; or return 1
    set -l old "$PWD"
    cd -- (string sub -s 2 -- "$reply" | string collect); or return $status
    switch "$reply"
        case 'B*'
            set -eg _pplz_back[-1]
            set -ga _pplz_forward "$old"
        case 'F*'
            set -eg _pplz_forward[-1]
            set -ga _pplz_back "$old"
        case 'N*'
            if test "$PWD" != "$old"
                set -ga _pplz_back "$old"
                set -g _pplz_forward ''
            end
    end
    return 0
end
