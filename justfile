# Copyright (C) 2023

# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.

# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.

# You should have received a copy of the GNU General Public License
# along with this program.  If not, see <http://www.gnu.org/licenses/>.

# Justfile for efire
# Antonio Corbi 2023.09.22

# Aliases

alias b := build
alias r := run
alias d := doc

# List this help
@default:
    just --list

# Build the docs
@doc:
    echo Building docs
    echo egui-js docs...
    cargo doc -q -p eframe_template --document-private-items --no-deps
    xdg-open target/doc/egui_js/index.html

# Update packages
@update:
  cargo update

# Build gui crate
@build:
    echo Building GUI...
    cargo b

# Run gui crate
@run:
    #! /bin/sh
    echo Running GUI...
    if [[ $(grep -ci nixos /etc/lsb-release) > 1 ]]; then
      nix-shell shell.nix --command "cargo r"
    else
      cargo r --release
    fi

for:
  for file in `ls .`; do \
    echo $file; \
  done
