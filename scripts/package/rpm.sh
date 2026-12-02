# SPDX-License-Identifier: GPL-3.0-or-later
# Shared RPM build step. Source this file after `common.sh`.

# Usage: build_rpm <spec> <mapped-version> <dist-suffix>
build_rpm() {
    local spec=$1 version=$2 suffix=$3 top_dir=$work_dir/rpmbuild
    mkdir -p "$top_dir/SOURCES"
    tar -C "$work_dir" -czf "$top_dir/SOURCES/telegraph.tar.gz" telegraph
    # The file name has no release number (plan section 5.2).
    rpmbuild -bb "$spec" \
        --define "_topdir $top_dir" \
        --define "pkg_version $version" \
        --define "_rpmfilename %%{NAME}-%%{VERSION}$suffix.%%{ARCH}.rpm"
    publish "$top_dir/RPMS/telegraph-$version$suffix.x86_64.rpm"
}
