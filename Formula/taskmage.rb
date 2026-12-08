class Taskmage < Formula
  desc "Modern terminal task and todo manager with Markdown file persistence"
  homepage "https://github.com/thaberkern/TaskMage"
  version "0.8.0"
  license "MIT"

  if OS.mac? && Hardware::CPU.arm?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.8.0/taskmage-aarch64-apple-darwin.tar.gz"
    sha256 "ea95fb8aa732b5de59eba1b55db965c12a9d0e6c26b3c6e59701d5b046f2145a"
  elsif OS.mac? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.8.0/taskmage-x86_64-apple-darwin.tar.gz"
    sha256 "3a3ffaa024dfd5d04474337fbca93b4e361b60affb40f9acd53f7fc261308b7d"
  elsif OS.linux? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v0.8.0/taskmage-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "37faf8c737596cb2a7ce58fe4452b04effb537478b3fc889dd4345bfdd89b7a0"
  end

  def install
    bin.install "taskmage"
  end

  test do
    assert_match "taskmage 0.8.0", shell_output("#{bin}/taskmage --version")
  end
end
