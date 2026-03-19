def _openai_release_asset_url(release_tag, asset_name):
    return "https://github.com/openai/codex/releases/download/{tag}/{asset_name}".format(
        tag = release_tag,
        asset_name = asset_name,
    )

def musl_release_asset(name, release_tag, asset_name, override_zip_env):
    native.genrule(
        name = name,
        outs = [asset_name],
        cmd = """
set -euo pipefail
override_zip="$${{{override_zip_env}:-}}"
if [ -n "$$override_zip" ]; then
  case "$$override_zip" in
    http://*|https://*|file://*)
      tmp_zip="$(@D)/override.zip"
      curl -L -f -s "$$override_zip" -o "$$tmp_zip"
      unzip -p "$$tmp_zip" "{asset_name}" > "$@"
      ;;
    *)
      unzip -p "$$override_zip" "{asset_name}" > "$@"
      ;;
  esac
else
  curl -L -f -s "{default_url}" -o "$@"
fi
""".format(
            asset_name = asset_name,
            default_url = _openai_release_asset_url(release_tag, asset_name),
            override_zip_env = override_zip_env,
        ),
    )
