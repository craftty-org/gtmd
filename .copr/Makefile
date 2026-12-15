# Used by COPR's SCM source type with build method "make srpm".
.RECIPEPREFIX := >

SPEC_FILE := $(CURDIR)/gtmd.spec
outdir    ?= $(CURDIR)

NAME         := gtmd
VERSION      := 0.3.0
UPSTREAM_DIR := gtmd-$(VERSION)
SRC_URL      := https://github.com/craftty-org/gtmd/archive/refs/tags/v$(VERSION).tar.gz

.PHONY: srpm
srpm:
> @echo "CURDIR=$(CURDIR) SPEC_FILE=$(SPEC_FILE) outdir=$(outdir) VERSION=$(VERSION)"
> dnf -y install cargo rust rpm-build curl tar xz git gcc cmake
> curl -fsSL -o $(NAME)-$(VERSION).tar.gz $(SRC_URL)
> tar -xzf $(NAME)-$(VERSION).tar.gz
> cd $(UPSTREAM_DIR) && cargo vendor vendor > /dev/null
> tar -cJf $(NAME)-$(VERSION)-vendor.tar.xz -C $(UPSTREAM_DIR) vendor
> rpmbuild -bs $(SPEC_FILE) --define "_sourcedir $(CURDIR)" --define "_srcrpmdir $(outdir)"
