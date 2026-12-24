{
  account = "default";
  command = "command -v ssh-keygen >/dev/null || { echo 'ssh-keygen missing in guest'; exit 127; }; cd /workspace && SIGNING_KEY=/run/secrets/signing.key ./site sign && cp dist/SHA256SUMS.sig dist/SHA3SUMS.sig /oikos-out/";
  memMib = 1024;
  name = "sign-manifest";
  timeoutSeconds = 300;
  vcpu = 1;
  workspace = ./sign-workspace;
}
