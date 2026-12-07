class Taskmage < Formula
  desc "Modern terminal task and todo manager with Markdown file persistence"
  homepage "https://github.com/thaberkern/TaskMage"
  version "0.7.0"
  license "MIT"

  if OS.mac? && Hardware::CPU.arm?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.7.0/taskmage-aarch64-apple-darwin.tar.gz"
    sha256 "f6fbf136ca6cb9a3e45ba2940fd83dc50b888a854c1cef841b53392c92c75009"
  elsif OS.mac? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.7.0/taskmage-x86_64-apple-darwin.tar.gz"
    sha256 "c38aef0a4358c04a8b5c9321b41c8c8ac72a35988f9b36ab197571e411d91fa8"
  elsif OS.linux? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.7.0/taskmage-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "c11d4dd70a01230342b8392a441dd753672f889f7bc078f2f1f491c06d190118"
  end

  def install
    bin.install "taskmage"
  end

  test do
    assert_match "taskmage 0.7.0", shell_output("#{bin}/taskmage --version")
  end
end
