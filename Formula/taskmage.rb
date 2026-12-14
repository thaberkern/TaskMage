class Taskmage < Formula
  desc "Modern terminal task and todo manager with Markdown file persistence"
  homepage "https://github.com/thaberkern/TaskMage"
  version "1.0.0"
  license "MIT"

  if OS.mac? && Hardware::CPU.arm?
    url "https://github.com/thaberkern/TaskMage/releases/download/v1.0.0/taskmage-aarch64-apple-darwin.tar.gz"
    sha256 "9b498560b3d931cd534454e50395285675b0b6177f3c41b49f21fd00360fea9d"
  elsif OS.mac? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v1.0.0/taskmage-x86_64-apple-darwin.tar.gz"
    sha256 "321243dbcec0d76ed2d96724dd3a235ad29460a76481f74ee75225857a3c4d9b"
  elsif OS.linux? && Hardware::CPU.intel?
    url "https://github.com/thaberkern/TaskMage/releases/download/v1.0.0/taskmage-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "b35390f545462c00091dc6b8cc417d62ba74c223c1905fe927bd75a7908f7cb3"
  end

  def install
    bin.install "taskmage"
  end

  test do
    assert_match "taskmage 1.0.0", shell_output("#{bin}/taskmage --version")
  end
end
