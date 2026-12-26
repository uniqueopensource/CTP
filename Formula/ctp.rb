class Ctp < Formula
  desc "Pack and mask context locally with verifiable receipts"
  homepage "https://uniqueoss.com/ctp"
  version "0.1.0"
  license any_of: ["MIT", "Apache-2.0"]
  base = "https://github.com/uniqueopensource/CTP/releases/download/v#{version}"
  arch = Hardware::CPU.arm? ? "aarch64" : "x86_64"
  target = OS.mac? ? "#{arch}-apple-darwin" : "#{arch}-unknown-linux-musl"
  file = "ctp-#{version}-#{target}.tar.gz"
  url "#{base}/#{file}"
  hashes = JSON.parse(File.read(File.join(__dir__, "ctp.sha256.json")))
  sha256 hashes.fetch(file)

  def install
    bin.install "ctp"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ctp --version")
  end
end
