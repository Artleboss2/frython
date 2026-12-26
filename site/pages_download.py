# -*- coding: utf-8 -*-
"""Page Téléchargements."""
from site_core import (
    SITE, VERSION, DATE_FR, REPO, ISSUES, RELEASES, RELEASE_TAG, DL_SETUP, DL_EXE, DL_FRIFRI, DL_SUMS,
    SHA_SETUP, SHA_EXE, SHA_FRIFRI, SIZE_SETUP, SIZE_EXE, SIZE_FRIFRI, SIZE_SETUP_COURT, SIZE_EXE_COURT, SIZE_FRIFRI_COURT, code_block, callout, table, icon, e, layout,
    page_hero, shared_tabs, tab_panel, write,
)
from search_index import add

BADGE_OK = '<span class="badge badge-success">Recommandé</span>'
BADGE_LTS = '<span class="badge badge-muted">Non défini</span>'
BADGE_NIGHTLY = '<span class="badge badge-muted">Non publié</span>'


def check_li(text):
    return '<li>%s<span>%s</span></li>' % (icon("check", 14), text)


def build_download():
    # --- Cartes communes -------------------------------------------------
    py1x_code = code_block("pip install frython\npython -m frython bonjour.fy", "shell", "terminal", compact=True)
    py1x = f"""<div class="dl-card">
  <span class="badge badge-muted">Compatibilité 1.x</span>
  <h3>Ancien paquet Python</h3>
  <p>Le dossier <code>frython/</code> reste disponible pour l'ancien paquet <code>pip install frython</code> (transpileur Python). Le binaire natif <code>frython.exe</code> ne l'utilise pas et Python n'est pas requis pour l'exécution.</p>
  {py1x_code}
</div>"""

    windows_left = f"""<div class="dl-card is-recommended">
  <span class="badge badge-success">Recommandé pour Windows</span>
  <h2>Installateur Windows</h2>
  <p><code>Frython-Setup-{VERSION}.exe</code> — interface sombre personnalisée (Inno Setup 6). Installation pour l'utilisateur courant, sans droits administrateur. Ajoute <code>frython</code> au <code>PATH</code>, associe les fichiers <code>.fy</code> et copie exemples, documentation et les 13 paquets officiels de <code>bibliotheque/</code>.</p>
  <ul class="dl-meta-list">
    {check_li("<strong>Taille :</strong> " + SIZE_SETUP)}
    {check_li("<strong>Systèmes :</strong> Windows 10 / 11 (64 bits)")}
    {check_li("<strong>Prérequis :</strong> aucun — Python n'est pas nécessaire")}
    {check_li("<strong>Désinstallation :</strong> Paramètres → Applications → Frython")}
  </ul>
  <div class="dl-actions">
    <a class="btn btn-primary magnetic" href="{DL_SETUP}" download>{icon('download', 15)} Télécharger l'installateur</a>
    <a class="btn btn-ghost" href="{RELEASE_TAG}" target="_blank" rel="noopener">Notes de version</a>
  </div>
  <div class="checksum mt-3"><span class="small muted">SHA-256</span><code>{SHA_SETUP}</code><button class="copy-btn" type="button" data-copy="{SHA_SETUP}" aria-label="Copier l'empreinte SHA-256 de l'installateur">{icon('copy', 13)} Copier</button></div>
</div>"""

    portable = f"""<div class="dl-card">
  <span class="badge">Portable</span>
  <h3>Exécutable autonome <code>frython.exe</code></h3>
  <p>Un seul fichier natif écrit en Rust. Placez-le où vous voulez et lancez <code>frython.exe programme.fy</code> : aucun Python, aucune installation, aucune dépendance. Installez les paquets du dépôt <code>fryfri</code> avec <code>frython --install NOM</code> (nom sans <code>.fy</code>) : placez pour cela <code>fryfri.exe</code> à côté de <code>frython.exe</code> (ou dans le <code>PATH</code>), ce que fait déjà l'installateur Windows. S'il manque, <code>frython --install</code> le télécharge automatiquement (SHA-256 vérifié).</p>
  <ul class="dl-meta-list">
    {check_li("<strong>Taille :</strong> " + SIZE_EXE)}
    {check_li("<strong>Usage :</strong> ligne de commande, CI, clé USB")}
  </ul>
  <div class="dl-actions">
    <a class="btn btn-secondary btn-sm" href="{DL_EXE}" download>{icon('download', 14)} Télécharger frython.exe</a>
    <a class="btn btn-ghost btn-sm" href="{DL_SUMS}">SHA256SUMS.txt</a>
  </div>
  <div class="checksum mt-3"><span class="small muted">SHA-256</span><code>{SHA_EXE}</code><button class="copy-btn" type="button" data-copy="{SHA_EXE}" aria-label="Copier l'empreinte SHA-256 de frython.exe">{icon('copy', 13)} Copier</button></div>
</div>"""

    fryfri = f"""<div class="dl-card">
  <span class="badge">Compagnon</span>
  <h3><code>fryfri.exe</code> — paquets du dépôt fryfri</h3>
  <p>Binaire compagnon pour créer, installer, mettre à jour, lister et désinstaller les paquets du dépôt <code>Artleboss2/fryfri</code> ; <code>frython --install NOM</code> lui délègue l'installation et accepte le nom seul, sans <code>.fy</code>. Placez-le à côté de <code>frython.exe</code> (ou dans le <code>PATH</code>). Déjà inclus dans l'installateur Windows ; <code>frython --install</code> le télécharge automatiquement s'il manque.</p>
  <ul class="dl-meta-list">
    {check_li("<strong>Taille :</strong> " + SIZE_FRIFRI)}
    {check_li("<strong>Usage :</strong> <code>frython --install geometrie</code>")}
  </ul>
  <div class="dl-actions">
    <a class="btn btn-secondary btn-sm" href="{DL_FRIFRI}" download>{icon('download', 14)} Télécharger fryfri.exe</a>
    <a class="btn btn-ghost btn-sm" href="{DL_SUMS}">SHA256SUMS.txt</a>
  </div>
  <div class="checksum mt-3"><span class="small muted">SHA-256</span><code>{SHA_FRIFRI}</code><button class="copy-btn" type="button" data-copy="{SHA_FRIFRI}" aria-label="Copier l'empreinte SHA-256 de fryfri.exe">{icon('copy', 13)} Copier</button></div>
</div>"""

    ps_hash_cmd = f"Get-FileHash .\\frython.exe -Algorithm SHA256\nGet-FileHash .\\fryfri.exe -Algorithm SHA256\nGet-FileHash .\\Frython-Setup-{VERSION}.exe -Algorithm SHA256"
    integrity = f"""<div class="dl-card">
  <span class="badge badge-muted">Intégrité</span>
  <h3>Vérifier avant d'exécuter</h3>
  <p>Comparez l'empreinte SHA-256 de votre téléchargement avec les valeurs de cette page et le fichier <code>SHA256SUMS.txt</code>. Aucune signature PGP n'est publiée à ce jour.</p>
  {code_block(ps_hash_cmd, "powershell", "PowerShell", compact=True)}
  <div class="dl-actions"><a class="btn btn-ghost btn-sm" href="{DL_SUMS}">Télécharger SHA256SUMS.txt</a></div>
</div>"""

    source_cmd = "git clone https://github.com/Artleboss2/frython.git\ncd frython/natif\ncargo build --release\n./target/release/frython --version"

    def source_card(os_name, prereq, note):
        return f"""<div class="dl-card is-recommended">
  <span class="badge badge-success">Depuis les sources</span>
  <h2>Compiler Frython sur {os_name}</h2>
  <p>Aucun binaire précompilé {os_name} n'est publié à ce jour. Le code Rust se compile avec Cargo, sans dépendance externe : c'est la voie prévue pour {os_name}. {note}</p>
  <ul class="dl-meta-list">
    {check_li("<strong>Prérequis :</strong> " + prereq)}
    {check_li("<strong>Binaire produit :</strong> <code>natif/target/release/frython</code>")}
    {check_li("<strong>Licence :</strong> MIT")}
  </ul>
  {code_block(source_cmd, "shell", "terminal", compact=True)}
  <div class="dl-actions">
    <a class="btn btn-primary magnetic" href="{REPO}" target="_blank" rel="noopener">{icon('github', 15)} Dépôt GitHub</a>
    <a class="btn btn-ghost" href="../docs/#installation">Guide d'installation</a>
  </div>
</div>"""

    os_tabs = shared_tabs("os", [("windows", "Windows"), ("macos", "macOS"), ("linux", "Linux")], "Système d'exploitation")
    for k in ("windows", "macos", "linux"):
        os_tabs = os_tabs.replace('data-tab-panel="%s"' % k, 'data-tab-panel="%s" data-os-tab="%s"' % (k, k))

    panel_windows = f'<div class="dl-grid">{windows_left}<div class="dl-stack">{portable}{fryfri}{py1x}</div></div>'
    panel_macos = f'<div class="dl-grid">{source_card("macOS", "Rust stable + Xcode Command Line Tools", "Aucun installeur macOS n\'est fourni.")}<div class="dl-stack">{py1x}{integrity}</div></div>'
    panel_linux = f'<div class="dl-grid">{source_card("Linux", "Rust stable + chaîne de compilation C (gcc / build-essential)", "Aucun paquet APT, Snap ou Flatpak n\'est publié.")}<div class="dl-stack">{py1x}{integrity}</div></div>'

    # --- Gestionnaires de paquets ---------------------------------------
    curl_cmd = f"curl -L -o frython.exe {DL_EXE}"
    managers = [
        ("curl", "Disponible", True, "Téléchargement direct du binaire Windows via HTTPS. Sous Windows 10/11, curl est inclus ; ce fichier .exe ne s'exécute pas sur macOS ni Linux.", code_block(curl_cmd, "shell", "curl", compact=True)),
        ("Homebrew", "Bientôt", False, "Aucune formule Homebrew n'est publiée. En attendant, compilez depuis les sources avec Cargo (guide macOS ci-dessus).", ""),
        ("Winget", "Bientôt", False, "Aucun manifeste Winget officiel n'est publié à ce jour. Utilisez l'installateur ou la commande PowerShell de téléchargement.", ""),
        ("Scoop", "Bientôt", False, "Aucun bucket Scoop officiel n'est maintenu à ce jour. Téléchargez l'installateur ou <code>frython.exe</code>.", ""),
        ("APT", "Bientôt", False, "Aucun dépôt APT ni paquet <code>.deb</code> n'est publié. Les binaires précompilés étant Windows uniquement, Linux compile depuis les sources.", ""),
        ("Docker", "Bientôt", False, "Aucune image Docker officielle n'est publiée. Aucune commande <code>docker pull</code> factice n'est affichée.", ""),
    ]
    managers_html = ""
    for name, status, ok, desc, extra in managers:
        badge_cls = "badge-success" if ok else "badge-muted"
        managers_html += (
            '<div class="manager-card"><h3>%s <span class="badge %s">%s</span></h3><p>%s</p>%s</div>'
            % (e(name), badge_cls, e(status), desc, extra)
        )

    warn_managers = callout(
        "warning",
        '<p><strong>Pas de formule Homebrew, Winget, Scoop, APT ni image Docker officielle à ce jour.</strong> '
        "N'utilisez pas de commandes trouvées ailleurs qui prétendraient installer Frython par ces canaux. "
        'Les sources et l\'installateur officiel sont sur <a href="' + RELEASES + '" target="_blank" rel="noopener">GitHub Releases</a>.</p>',
    )

    # --- Tableaux des versions ------------------------------------------
    version_rows = [
        ["<strong>Stable</strong>", f"<code>{VERSION}</code>", DATE_FR, BADGE_OK, "Installateur Windows + frython.exe + fryfri.exe + SHA256SUMS.txt"],
        ["LTS", "—", "—", BADGE_LTS, "Aucune branche LTS n'est maintenue pour l'instant"],
        ["Beta / Nightly", "—", "—", BADGE_NIGHTLY, "Pas de canal nocturne ni de préversion publique"],
    ]
    file_rows = [
        [
            f"<code>Frython-Setup-{VERSION}.exe</code>",
            f'{SIZE_SETUP_COURT}<br><span class="small muted">{SIZE_SETUP.split("(")[1].rstrip(")")}</span>',
            f'<span class="small"><code>{SHA_SETUP}</code></span>',
            f'<a class="btn btn-ghost btn-xs" href="{DL_SETUP}" download>Télécharger</a>',
        ],
        [
            "<code>frython.exe</code>",
            f'{SIZE_EXE_COURT}<br><span class="small muted">{SIZE_EXE.split("(")[1].rstrip(")")}</span>',
            f'<span class="small"><code>{SHA_EXE}</code></span>',
            f'<a class="btn btn-ghost btn-xs" href="{DL_EXE}" download>Télécharger</a>',
        ],
        [
            "<code>fryfri.exe</code>",
            f'{SIZE_FRIFRI_COURT}<br><span class="small muted">{SIZE_FRIFRI.split("(")[1].rstrip(")")}</span>',
            f'<span class="small"><code>{SHA_FRIFRI}</code></span>',
            f'<a class="btn btn-ghost btn-xs" href="{DL_FRIFRI}" download>Télécharger</a>',
        ],
        [
            "<code>SHA256SUMS.txt</code>",
            "&lt; 1 Ko",
            "Contient les trois empreintes ci-dessus",
            f'<a class="btn btn-ghost btn-xs" href="{DL_SUMS}">Télécharger</a>',
        ],
    ]

    warn_pgp = callout(
        "warning",
        "<p><strong>Signatures PGP non disponibles.</strong> Aucune clé publique PGP et aucune signature détachée ne sont publiées à ce jour. "
        "La vérification repose sur les empreintes SHA-256 de cette page et de <code>SHA256SUMS.txt</code>, publiées sur GitHub Releases. "
        "Vérifiez aussi que vous êtes bien sur <code>github.com/Artleboss2/frython</code>.</p>",
    )

    body = page_hero(
        f"Télécharger Frython™ {VERSION}",
        f"Installateur Windows vérifié par SHA-256, binaire autonome de {SIZE_EXE_COURT} ou fryfri.exe. Python n'est pas nécessaire à l'exécution. Licence MIT.",
        [("Accueil", ""), ("Téléchargements", None)],
        meta_html=(
            f'<span class="badge badge-success">Stable {VERSION}</span>'
            '<span class="badge">Windows 64 bits</span>'
            f'<span class="badge badge-muted">Publié le {DATE_FR}</span>'
        ),
        rel="../",
    ) + f"""
<div class="container" data-tabs-scope>
  <div class="dl-detect">{icon('cpu', 16)}<span>Système détecté : <strong data-detect-os>Windows</strong> · Architecture : <strong data-detect-arch>détection…</strong> — sélectionnez votre plateforme pour voir les fichiers adaptés.</span></div>
  <div class="os-tabs">{os_tabs}</div>
  {tab_panel("os", "windows", panel_windows, active=True)}
  {tab_panel("os", "macos", panel_macos)}
  {tab_panel("os", "linux", panel_linux)}
  <p class="small muted" style="margin-top:-14px;margin-bottom:22px">La détection est indicative et ne quitte pas votre navigateur. Les binaires précompilés officiels sont publiés pour Windows ; Linux et macOS compilent depuis les sources. Vous pouvez changer de système à tout moment.</p>

  <section class="dl-section" id="gestionnaires">
    <h2>Gestionnaires de paquets</h2>
    <p class="lead">Toutes les commandes ne sont pas encore publiées. Seule la ligne curl est disponible aujourd'hui ; les autres canaux sont signalés « Bientôt » tant qu'ils n'existent pas.</p>
    <div class="manager-grid">{managers_html}</div>
    {warn_managers}
  </section>

  <section class="dl-section" id="versions">
    <h2>Versions et intégrité</h2>
    <p class="lead">Canal stable actuel : Frython™ {VERSION}. Aucune branche LTS ni canal Nightly n'est publié à ce jour ; nous ne présentons pas de versions fictives.</p>
    {table(["Canal", "Version", "Date", "Statut", "Remarque"], version_rows)}
    <h3 class="mt-4">Fichiers de la version {VERSION}</h3>
    {table(["Fichier", "Taille", "SHA-256", "Lien"], file_rows)}
    {warn_pgp}
    <div class="dl-actions"><a class="btn btn-secondary btn-sm" href="{RELEASES}" target="_blank" rel="noopener">{icon('github', 14)} Toutes les versions publiées</a></div>
  </section>

  <section class="dl-section" id="desinstallation">
    <h2>Mettre à jour ou désinstaller proprement</h2>
    <p class="lead">Vos paquets installés dans <code>%USERPROFILE%\\.frython\\paquets</code> (Windows) ou <code>~/.frython/paquets</code> sont conservés lors d'une mise à jour du binaire.</p>
    <div class="two-col">
      <div class="dl-card">
        <h3>{icon('refresh', 16)} Mettre à jour</h3>
        <ol>
          <li><strong>Mise à jour automatique (Windows) :</strong> <code>frython --update</code> interroge GitHub Releases, compare les versions, vérifie le SHA-256 et remplace <code>frython.exe</code> et <code>fryfri.exe</code> (téléchargeur natif WinHTTP avec reprise et segments parallèles, sans <code>curl</code>). Les paquets installés dans <code>~/.frython/paquets</code> sont conservés.</li>
          <li><strong>Installateur Windows :</strong> téléchargez le nouvel <code>Frython-Setup-{VERSION}.exe</code> et exécutez-le ; il remplace les fichiers et met à jour le <code>PATH</code>.</li>
          <li><strong>Portable :</strong> remplacez simplement <code>frython.exe</code> par la nouvelle version.</li>
          <li><strong>Sources :</strong> <code>git pull</code> puis <code>cd natif &amp;&amp; cargo build --release</code>.</li>
          <li><strong>Vérifiez :</strong> ouvrez un nouveau terminal et tapez <code>frython --version</code> (attendu : <code>Frython {VERSION}</code>).</li>
        </ol>
      </div>
      <div class="dl-card">
        <h3>{icon('trash', 16)} Désinstaller</h3>
        <ol>
          <li><strong>Installateur Windows :</strong> Paramètres → Applications → Frython → Désinstaller, ou le raccourci « Désinstaller Frython » du menu Démarrer. Le dossier est retiré du <code>PATH</code>.</li>
          <li><strong>Portable :</strong> supprimez <code>frython.exe</code> et, si vous le souhaitez, le dossier <code>%USERPROFILE%\\.frython</code>.</li>
          <li><strong>Paquets :</strong> <code>frython --retirer-paquet nom</code> pour chacun, ou supprimez le dossier <code>~/.frython</code>.</li>
          <li><strong>Ancien paquet Python :</strong> <code>pip uninstall frython</code>.</li>
        </ol>
      </div>
    </div>
  </section>
</div>"""

    jsonld = {
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "SoftwareApplication", "name": "Frython", "softwareVersion": VERSION,
                "applicationCategory": "DeveloperApplication", "operatingSystem": "Windows 10, Windows 11",
                "downloadUrl": DL_SETUP, "softwareHelp": SITE + "docs/",
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
                "license": SITE + "legal/license/",
            },
            {
                "@type": "HowTo", "name": f"Installer Frython {VERSION} sous Windows", "totalTime": "PT1M",
                "step": [
                    {"@type": "HowToStep", "name": "Télécharger l'installateur", "text": f"Téléchargez Frython-Setup-{VERSION}.exe."},
                    {"@type": "HowToStep", "name": "Lancer l'installateur", "text": "Exécutez le fichier : aucun droit administrateur n'est demandé."},
                    {"@type": "HowToStep", "name": "Vérifier", "text": "Ouvrez un nouveau terminal et tapez frython --version."},
                ],
            },
        ],
    }
    page = layout(
        title=f"Télécharger Frython™ {VERSION} — installateur Windows et frython.exe autonome",
        desc=f"Téléchargez Frython™ {VERSION} : installateur Windows Frython-Setup-{VERSION}.exe ({SIZE_SETUP_COURT}, sans droits administrateur), frython.exe autonome ({SIZE_EXE_COURT}) ou fryfri.exe ({SIZE_FRIFRI_COURT}). Empreintes SHA-256, guide de mise à jour et de désinstallation.",
        path="download/", rel="../", active="download", body=body, jsonld=jsonld,
    )
    write("download/index.html", page)

    add("download", "Téléchargements", f"Télécharger Frython {VERSION}", "Installateur Windows, exécutable portable, empreintes SHA-256, compilation macOS/Linux, gestionnaires de paquets et guide de désinstallation.", "download/", body="télécharger download installer windows exe autonome sha256 sha-256 releases", tags="télécharger download installation")
    add("download", "Téléchargements · Windows", "Installateur Windows et exécutable portable", f"Frython-Setup-{VERSION}.exe sans droits administrateur et frython.exe autonome avec empreintes SHA-256.", "download/#versions", body="windows installateur setup exe portable frython.exe sha256")
    add("download", "Téléchargements · Gestionnaires", "Gestionnaires de paquets : curl, Homebrew, Winget, Scoop, APT, Docker", "Disponibilité réelle des canaux de distribution : curl direct disponible, Homebrew/Winget/Scoop/APT/Docker pas encore publiés.", "download/#gestionnaires", body="curl homebrew winget scoop apt docker paquets gestionnaires")
    add("download", "Téléchargements · Versions", f"Versions et intégrité : stable {VERSION}, SHA-256, PGP", "Tableau des canaux stable, LTS et nightly ; fichiers, tailles, empreintes SHA-256 et statut des signatures PGP.", "download/#versions", body="versions stables lts nightly sha256 sha-256 pgp intégrité")
    add("download", "Téléchargements · Désinstallation", "Mettre à jour ou désinstaller Frython", "Guide de mise à jour automatique avec frython --update, de l'installateur, du portable et des sources ; désinstallation propre de Frython et des paquets .fy.", "download/#desinstallation", body="mettre à jour mise à jour --update update désinstaller uninstall dépannage")
