# Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
# Copyright AGNTCY Contributors (https://github.com/agntcy)
# SPDX-License-Identifier: Apache-2.0

class AiCatalog < Formula
  desc "Command-line tool for inspecting, validating, and packaging AI Catalog documents"
  homepage "https://github.com/Agent-Card/ai-catalog-cli"
  version "0.10.0"
  license "Apache-2.0"
  head "https://github.com/Agent-Card/ai-catalog-cli.git", branch: "main"

  on_macos do
    on_arm do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.10.0/ai-catalog-darwin-arm64.tar.gz"
      sha256 "960903e842efc9edb2663077751c80606f4a9f1a3db0c505103844b16b4ee912"
    end

    on_intel do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.10.0/ai-catalog-darwin-amd64.tar.gz"
      sha256 "1e13c684cf49c35667267912258839e20fc6cfbb16681a42395d912220c175e5"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.10.0/ai-catalog-linux-arm64-gnu.tar.gz"
      sha256 "45e95ee9204d17e872f850088b76e3439f07d618a8216aadd0d95267648b8429"
    end

    on_intel do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.10.0/ai-catalog-linux-amd64-gnu.tar.gz"
      sha256 "0c5b5795eb9abeb0580257a547c71f1401362493be743092c51cfcba2e943689"
    end
  end

  def install
    bin.install "ai-catalog"
  end

  test do
    assert_match "ai-catalog", shell_output("#{bin}/ai-catalog --help")
  end
end
