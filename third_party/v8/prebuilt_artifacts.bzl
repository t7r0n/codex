def _openai_musl_asset_url(release_tag, asset_prefix, target):
    return "https://github.com/openai/codex/releases/download/{tag}/{prefix}-{target}.zip".format(
        tag = release_tag,
        prefix = asset_prefix,
        target = target,
    )

def musl_zip_asset(name, release_tag, asset_prefix, target, override_env):
    native.genrule(
        name = name,
        outs = ["{}-{}.zip".format(asset_prefix, target)],
        cmd = """
set -euo pipefail
url="$${{{override_env}:-{default_url}}}"
curl -L -f -s "$$url" -o "$@"
""".format(
            default_url = _openai_musl_asset_url(release_tag, asset_prefix, target),
            override_env = override_env,
        ),
    )

def extract_zip_member(name, src, out, member):
    native.genrule(
        name = name,
        srcs = [src],
        outs = [out],
        cmd = "unzip -p $(location {}) {} > $@".format(src, member),
    )
