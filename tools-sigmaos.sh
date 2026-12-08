#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# tools-sigmaos.sh - SigmaOS component interconnect tool

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMPONENT_NAME="sigmaos-ncat"

usage() {
    cat <<USAGE
Usage: $0 <command> [args...]

Commands:
  install     Install this component
  uninstall   Remove this component
  status      Show component status
  info        Show component information
  help        Show this help

Examples:
  $0 install
  $0 status
  $0 info
USAGE
}

cmd_install() {
    echo "Installing $COMPONENT_NAME..."
    sudo install -m 755 "$SCRIPT_DIR/sigmaos-ncat" /usr/local/bin/
    echo "Installed $COMPONENT_NAME to /usr/local/bin/"
}

cmd_uninstall() {
    echo "Uninstalling $COMPONENT_NAME..."
    sudo rm -f "/usr/local/bin/sigmaos-ncat"
    echo "Uninstalled $COMPONENT_NAME"
}

cmd_status() {
    if command -v sigmaos-ncat >/dev/null 2>&1; then
        echo "$COMPONENT_NAME is installed"
        sigmaos-ncat --help 2>/dev/null | head -5 || true
    else
        echo "$COMPONENT_NAME is not installed"
    fi
}

cmd_info() {
    echo "Component: $COMPONENT_NAME"
    echo "Description: ncat listener/client helper for TCP/UDP, file transfer, SSL"
    echo "Type: tool"
    echo "Version: 0.1.0"
    echo "License: GPL-3.0-or-later"
}

main() {
    case "${1:-help}" in
        install)   cmd_install ;;
        uninstall) cmd_uninstall ;;
        status)    cmd_status ;;
        info)      cmd_info ;;
        help|--help|-h) usage ;;
        *) echo "Unknown command: $1" >&2; usage; exit 1 ;;
    esac
}

main "$@"
