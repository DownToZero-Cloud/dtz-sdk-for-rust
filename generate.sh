#!/bin/bash
# generates the API crates: all of them, or only the ones named
#   ./generate.sh
#   ./generate.sh dtz-objectstore dtz-billing
#
# rust-template holds only what differs from the templates inside
# openapi-generator (last compared with 7.28.0), it takes every other file
# from its own. to compare after an update of the generator:
#   openapi-generator author template -g rust --library reqwest -o /tmp/upstream
#   diff -r /tmp/upstream rust-template

mappings=(--type-mappings 'file=Vec<u8>' --type-mappings 'DateTime=jiff::Timestamp')
for id in Feed Context Identity Role Task Job Service Execution; do
    mappings+=(--type-mappings "string+${id}Id=dtz_identifier::${id}Id")
done

crates=("$@")
[ $# -gt 0 ] || crates=(dtz-billing dtz-containerregistry dtz-core dtz-identity dtz-observability dtz-containers dtz-rss2email dtz-objectstore)

for crate in "${crates[@]}"; do
    options=()
    if [ "$crate" = dtz-core ]; then
        options=(--type-mappings 'string+VolumeId=dtz_identifier::VolumeId' --additional-properties supportMultipleResponses=true)
    fi
    rm -r "$crate/src"
    openapi-generator generate -i "$crate-api.yaml" -g rust -o "$crate" --package-name "$crate" -t rust-template "${mappings[@]}" "${options[@]}" || exit 1
    rm -r "$crate/git_push.sh" "$crate/.gitignore" "$crate/.travis.yml" "$crate/.openapi-generator" "$crate/.openapi-generator-ignore"

    # the template gives every crate the same dependencies. cargo fails the build
    # on one a crate does not use, so it goes where the generated code has no use for it
    for dependency in dtz-identifier serde_repr; do
        grep -rq "${dependency//-/_}" "$crate/src" || sed -i.bak "/^$dependency = /d" "$crate/Cargo.toml"
    done
    rm -f "$crate/Cargo.toml.bak"
done

cd dtz && cargo build --features full && cd ..
