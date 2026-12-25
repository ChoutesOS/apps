# choutes-app-identity: what the stock apps are called and which icon they
# use in Start, search and Open with. A table and a generator, no C++.
#
# identity.json             the names, in English and French
# choutes-app-overrides        writes them next to the stock .desktop files
# choutes-app-overrides.sh     puts that folder first in XDG_DATA_DIRS
#
# Window titles still carry the app's own name: Qt adds it, no setting
# changes it, and it goes away with each app Choutes replaces.

install(PROGRAMS choutes-app-overrides DESTINATION libexec/choutes-app-identity)
install(FILES identity.json DESTINATION ${KDE_INSTALL_DATADIR}/choutes/app-identity)
install(FILES choutes-app-overrides.sh DESTINATION /etc/xdg/plasma-workspace/env)

if(BUILD_TESTING)
    add_subdirectory(tests)
endif()
