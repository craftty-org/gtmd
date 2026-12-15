%global debug_package %{nil}
%global cargo_features mpris,youtube

Name:           gtmd
Version:        0.3.0
Release:        1%{?dist}
Summary:        Background audio daemon for gtm

License:        GPL-3.0-only
URL:            https://github.com/craftty-org/gtmd
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz#/%{name}-%{version}.tar.gz
Source1:        %{name}-%{version}-vendor.tar.xz

ExclusiveArch:  %{rust_arches}

BuildRequires:  cargo-rpm-macros >= 24
BuildRequires:  gcc
BuildRequires:  cmake
BuildRequires:  pkgconfig
BuildRequires:  pkgconfig(alsa)
BuildRequires:  pkgconfig(opus)

%description
gtmd is the background audio daemon for gtm. It owns audio output, library,
cache, lyrics/scrobbling, and MPRIS integration.

%prep
%autosetup -n %{name}-%{version} -a1
%cargo_prep -v vendor

%build
export RUSTFLAGS="%{build_rustflags}"
export CARGO_PROFILE_RELEASE_LTO=thin
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
%{__cargo} build %{__cargo_common_opts} --offline --release -p gtmd --features %{cargo_features}
%{cargo_license_summary}
%{cargo_license} > LICENSE.dependencies
%{cargo_vendor_manifest}

%install
install -Dpm 0755 target/release/gtmd %{buildroot}%{_bindir}/gtmd
install -Dpm 0644 dist/gtmd.service %{buildroot}%{_userunitdir}/gtmd.service

%files
%license LICENSE
%license LICENSE.dependencies
%license cargo-vendor.txt
%doc README.md
%{_bindir}/gtmd
%{_userunitdir}/gtmd.service

%changelog
* Tue Dec 15 2026 prjctimg <prjctimg@outlook.com> - 0.3.0-1
- Initial standalone gtmd package
