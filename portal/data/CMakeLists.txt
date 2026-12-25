# How xdg-desktop-portal finds this backend, and how it is started.

set(CHOUTES_PORTAL_INTERFACES
    org.freedesktop.impl.portal.ScreenCast
    org.freedesktop.impl.portal.RemoteDesktop
    org.freedesktop.impl.portal.Clipboard)
if(CHOUTES_PORTAL_ACCESS)
    list(APPEND CHOUTES_PORTAL_INTERFACES org.freedesktop.impl.portal.Access)
endif()
list(JOIN CHOUTES_PORTAL_INTERFACES ";" CHOUTES_PORTAL_INTERFACE_LIST)

configure_file(choutes.portal.in choutes.portal @ONLY)
configure_file(org.freedesktop.impl.portal.desktop.choutes.service.in
               org.freedesktop.impl.portal.desktop.choutes.service @ONLY)
configure_file(org.freedesktop.impl.portal.desktop.choutes.desktop.in
               org.freedesktop.impl.portal.desktop.choutes.desktop @ONLY)
configure_file(xdg-desktop-portal-choutes.service.in xdg-desktop-portal-choutes.service @ONLY)

install(FILES ${CMAKE_CURRENT_BINARY_DIR}/choutes.portal
        DESTINATION ${KDE_INSTALL_DATADIR}/xdg-desktop-portal/portals)
install(FILES ${CMAKE_CURRENT_BINARY_DIR}/org.freedesktop.impl.portal.desktop.choutes.service
        DESTINATION ${KDE_INSTALL_DBUSSERVICEDIR})
install(FILES ${CMAKE_CURRENT_BINARY_DIR}/org.freedesktop.impl.portal.desktop.choutes.desktop
        DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES ${CMAKE_CURRENT_BINARY_DIR}/xdg-desktop-portal-choutes.service
        DESTINATION ${KDE_INSTALL_SYSTEMDUSERUNITDIR})
install(FILES xdg-desktop-portal-choutes.notifyrc DESTINATION ${KDE_INSTALL_KNOTIFYRCDIR})
