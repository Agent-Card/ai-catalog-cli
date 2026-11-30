# Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
# Copyright AGNTCY Contributors (https://github.com/agntcy)
# SPDX-License-Identifier: Apache-2.0

class AiCatalog < Formula
  desc "Command-line tool for inspecting, validating, and packaging AI Catalog documents"
  homepage "https://github.com/Agent-Card/ai-catalog-cli"
  version "0.9.0"
  license "Apache-2.0"
  head "https://github.com/Agent-Card/ai-catalog-cli.git", branch: "main"

  on_macos do
    on_arm do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.9.0/ai-catalog-darwin-arm64.tar.gz"
      sha256 "b8bbc1ad3dd74bdf8d5e985736391cd6f75e0607bc12cfcfeb683e5a64441c66"
    end

    on_intel do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.9.0/ai-catalog-darwin-amd64.tar.gz"
      sha256 "d921ee056f8705654d0d9fc18bc8a901a55d4d10b5e3ee95b07c5e571ceee6a0"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.9.0/ai-catalog-linux-arm64-gnu.tar.gz"
      sha256 "a5ee8e682dd5ad00739158cf493c0d24d118669c716cebee705fa160bbdfdfbf"
    end

    on_intel do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.9.0/ai-catalog-linux-amd64-gnu.tar.gz"
      sha256 "71fb25d283c88f6169aaef0cbc72e14e5bc65c03489f5943168a9678fb4a95e3"
    end
  end

  def install
    bin.install "ai-catalog"
  end

  test do
    assert_match "ai-catalog", shell_output("#{bin}/ai-catalog --help")
  end
end
