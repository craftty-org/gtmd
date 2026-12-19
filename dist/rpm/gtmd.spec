# gtmd RPM Spec (staged build; used by CI release workflow)
%global debug_package %{nil}

Name: gtmd
Version: %{gtmd_version}
Release: 1%{?dist}
Summary: gtm background audio daemon
License: GPL-3.0-only
URL: https://gtmd.dev

%description
gtmd is the background audio daemon for gtm. It keeps playback alive and
serves clients over a local IPC socket.

%install
mkdir -p %{buildroot}/usr
cp -a %{gtmd_staging}/usr/* %{buildroot}/usr/

%files
%license /usr/share/licenses/gtmd/LICENSE
%{_bindir}/gtmd
/usr/lib/systemd/user/gtmd.service
%{_mandir}/man1/gtmd.1*
%{_mandir}/man1/gtmd-ipc.1*
%{_datadir}/bash-completion/completions/gtmd
%{_datadir}/zsh/site-functions/_gtmd
%{_datadir}/fish/vendor_completions.d/gtmd.fish
%{_datadir}/elvish/lib/gtmd.elv
%{_datadir}/powershell/Modules/gtmd.ps1

%changelog
* %{gtmd_changelog_date} prjctimg <prjctimg@outlook.com> - %{gtmd_version}-1
- Release %{gtmd_version}
