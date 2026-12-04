# Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
# Copyright AGNTCY Contributors (https://github.com/agntcy)
# SPDX-License-Identifier: Apache-2.0

class AiCatalogAT01 < Formula
  desc "Command-line tool for inspecting, validating, and packaging AI Catalog documents"
  homepage "https://github.com/Agent-Card/ai-catalog-cli"
  version "0.1.0"
  license "Apache-2.0"
  keg_only :versioned_formula

  on_macos do
    on_arm do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.1.0/ai-catalog-darwin-arm64.tar.gz"
      sha256 "5a042610040f9c5545d910de0e7156cd2d8202e94794891891e0c677057fc38c"
    end

    on_intel do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.1.0/ai-catalog-darwin-amd64.tar.gz"
      sha256 "3e1c78fe63a8fa43d6c079d80d43c70ead8a4261ee84730bf7de5cb99bf4253b"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.1.0/ai-catalog-linux-arm64-gnu.tar.gz"
      sha256 "b7c58f36da89402f22effc3a0f3eb45c019868cda0b3eeab982782ab5e14e41a"
    end

    on_intel do
      url "https://github.com/Agent-Card/ai-catalog-cli/releases/download/v0.1.0/ai-catalog-linux-amd64-gnu.tar.gz"
      sha256 "5f32e5ccc3df8f3a50661e32d03f24ff57c633a2a28bc7188de6fff17f9a4646"
    end
  end

  def install
    bin.install "ai-catalog"
  end

  test do
    assert_match "ai-catalog", shell_output("#{bin}/ai-catalog --help")
  end
end
