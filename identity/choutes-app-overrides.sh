# Read by the session at login: the renamed .desktop files come before the
# stock ones. Sourced, so no exit and nothing printed.
choutes_overrides=/usr/share/choutes/app-overrides
case ":${XDG_DATA_DIRS:=/usr/local/share:/usr/share}:" in
    *":$choutes_overrides:"*) ;;
    *) XDG_DATA_DIRS="$choutes_overrides:$XDG_DATA_DIRS" ;;
esac
export XDG_DATA_DIRS
unset choutes_overrides
