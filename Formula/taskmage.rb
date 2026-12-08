class Taskmage < Formula
  desc "Modern terminal task and todo manager with Markdown file persistence"
  homepage "https://github.com/thaberkern/TaskMage"
  version "0.9.1"
  license "MIT"

  if OS.mac? && Hardware::CPU.arm?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.9.1/taskmage-aarch64-apple-darwin.tar.gz"
    sha256 "994479822fcff0e8db216880696b7acb142dae18c4928a853d7d772f38287f76"
  elsif OS.mac? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.9.1/taskmage-x86_64-apple-darwin.tar.gz"
    sha256 "f2f97e4206d9d752e88666e193d98242c64f06a8a8571e6eecd69a4e2caf9d99"
  elsif OS.linux? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.9.1/taskmage-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "79e48085f6e4e88b7cb1ea0d4c3f68dcfbf01ca44267000587398f934569d4ef"
  end

  def install
    bin.install "taskmage"
  end

  test do
    assert_match "taskmage 0.9.1", shell_output("#{bin}/taskmage --version")
  end
end
