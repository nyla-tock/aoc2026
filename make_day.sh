#!/bin/bash

usage() {
    echo "USAGE: $0 DAY_NUMBER"
}

if [ -z "$1" ]; then
    usage
    exit 1;
fi

DAY_STR=""
if [ ${#1} -eq 1 ]; then
    DAY_STR="day0${1}"
else
    DAY_STR="day${1}"
fi

cargo new $DAY_STR
rm -r $DAY_STR
cp -r template $DAY_STR

sed -i "s/name = \"template\"/name = \"${DAY_STR}\"/"  ${DAY_STR}/Cargo.toml
