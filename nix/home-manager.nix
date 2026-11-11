self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.whatsvoid;
  json = pkgs.formats.json { };
  # paths.rs: ProjectDirs::from("me", "paolino", "whatsvoid").
  configDir =
    if pkgs.stdenv.hostPlatform.isDarwin then
      "${config.home.homeDirectory}/Library/Application Support/me.paolino.whatsvoid"
    else
      "${config.xdg.configHome}/whatsvoid";
  declared = json.generate "whatsvoid-settings.json" cfg.settings;
  jq = lib.getExe pkgs.jq;
  readSecret = key: path: ''
    if [[ -r ${lib.escapeShellArg path} ]]; then
      whatsvoidSecrets+=(--rawfile ${lib.escapeShellArg key} ${lib.escapeShellArg path})
    else
      warnEcho ${lib.escapeShellArg "WhatsVoid: cannot read ${path}, keeping the current ${key}"}
    fi
  '';
in
{
  options.programs.whatsvoid = {
    enable = lib.mkEnableOption "WhatsVoid, a native WhatsApp client";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "whatsvoid.packages.\${pkgs.stdenv.hostPlatform.system}.default";
      description = "The WhatsVoid package to install.";
    };

    settings = lib.mkOption {
      type = lib.types.attrsOf json.type;
      default = { };
      example = lib.literalExpression ''
        {
          check_for_updates = false;
          message_sound = "none";
          theme = "dark";
        }
      '';
      description = ''
        Keys merged into WhatsVoid's `settings.json` on every activation. Keys
        left out keep whatever the app last saved, so window geometry, recent
        emoji and the lock verifiers survive. A key declared here is reset on
        the next activation if it is changed in the app. Per-account preferences
        such as read receipts live in each account's own file and cannot be
        declared here. Restart WhatsVoid after
        activation: it reads the file at start, and its next save writes back
        the values it holds in memory.

        Values are copied to the Nix store, which every local user can read.
        Give secrets, such as proxy credentials or `giphy_key`, through
        {option}`programs.whatsvoid.secretFiles` instead.
      '';
    };

    secretFiles = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = lib.literalExpression ''
        {
          proxy = config.sops.secrets.whatsvoid-proxy.path;
        }
      '';
      description = ''
        Keys of `settings.json` whose string values are read at activation from
        these files, for example secrets decrypted by sops-nix or agenix, so
        they never enter the Nix store. Give each path as a string: a Nix path
        literal would be copied to the store. A trailing newline is dropped. A
        file that cannot be read leaves that key as it is, with a warning; a
        secret manager that decrypts after activation fills it on the next
        activation.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = builtins.all (key: !(cfg.settings ? ${key})) (builtins.attrNames cfg.secretFiles);
        message = "programs.whatsvoid: a key cannot be in both settings and secretFiles.";
      }
    ];

    home.packages = [ cfg.package ];

    # settings.json cannot be a store symlink: the app replaces it whole on
    # every change and keeps its own state in it.
    home.activation.whatsvoidSettings = lib.mkIf (cfg.settings != { } || cfg.secretFiles != { }) (
      lib.hm.dag.entryAfter [ "writeBoundary" ] ''
        whatsvoidDir=${lib.escapeShellArg configDir}
        whatsvoidFile="$whatsvoidDir/settings.json"
        run mkdir -p -m 700 "$whatsvoidDir"
        if [[ ! -e "$whatsvoidFile" ]]; then
          # A file without a version is migrated as one from older releases,
          # which would replace an explicit beige or black wallpaper.
          whatsvoidBase='{"version":1}'
        elif whatsvoidBase=$(${jq} -ce objects "$whatsvoidFile" 2>/dev/null); then
          :
        else
          warnEcho "WhatsVoid: $whatsvoidFile is not a JSON object, leaving it unchanged"
          whatsvoidBase=
        fi
        if [[ -z "$whatsvoidBase" ]]; then
          :
        elif [[ -v DRY_RUN ]]; then
          echo "Would merge ${declared} into $whatsvoidFile"
        else
          whatsvoidSecrets=()
          ${lib.concatStrings (lib.mapAttrsToList readSecret cfg.secretFiles)}
          whatsvoidTmp=$(mktemp "$whatsvoidDir/.settings.json.XXXXXX")
          ${jq} --slurpfile __whatsvoidDeclared ${declared} "''${whatsvoidSecrets[@]}" \
            '. * $__whatsvoidDeclared[0] * ($ARGS.named | del(.__whatsvoidDeclared) | map_values(rtrimstr("\n")))' \
            <<< "$whatsvoidBase" > "$whatsvoidTmp"
          chmod 600 "$whatsvoidTmp"
          mv "$whatsvoidTmp" "$whatsvoidFile"
        fi
        unset whatsvoidDir whatsvoidFile whatsvoidBase whatsvoidSecrets whatsvoidTmp
      ''
    );
  };
}
