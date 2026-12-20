# -*- coding: utf-8 -*-
"""Génère les PDF des documents légaux Frython à partir de site/contenu_legal.py.

Usage : python site/generer_pdf_legaux.py
Sortie : docs/legal/pdf/<slug>.pdf et docs/legal/pdf/frython-documents-legaux.pdf

Dépendance de génération : reportlab et pypdf (non nécessaires à l'exécution du site).
"""
from __future__ import annotations

import re
import sys
from html.parser import HTMLParser
from io import BytesIO
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER, TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen import canvas
from reportlab.platypus import (
    HRFlowable, Image, KeepTogether, PageBreak, Paragraph, SimpleDocTemplate,
    Spacer, Table, TableStyle, XPreformatted,
)

sys.path.insert(0, str(Path(__file__).resolve().parent))
from site_core import DATE_FR, DOCS, LASTMOD, REPO, SITE, VERSION  # noqa: E402
from contenu_legal import PAGES  # noqa: E402

PDF_DIR = DOCS / "legal" / "pdf"
LEGAL_NOTE = (
    "<b>Information juridique.</b> Ce document est fourni à titre d'information juridique "
    "générale et ne constitue pas un avis juridique individualisé. Pour une situation "
    "particulière, consultez un avocat membre du Barreau du Québec ou un notaire membre de "
    "la Chambre des notaires du Québec. Les textes de loi cités prévalent sur tout résumé."
)

# Palette proche de la charte du site, adaptée à l'impression.
NAVY = colors.HexColor("#16233a")
INK = colors.HexColor("#1b2433")
MUTED = colors.HexColor("#596579")
GOLD = colors.HexColor("#b08a43")
GOLD_LIGHT = colors.HexColor("#f3ead6")
LINE = colors.HexColor("#d5dce6")
SOFT = colors.HexColor("#f4f6fa")

FONT_REG = "Helvetica"
FONT_BOLD = "Helvetica-Bold"
FONT_ITALIC = "Helvetica-Oblique"
FONT_MONO = "Courier"
for name, path in (
    ("FrythonSans", "C:/Windows/Fonts/segoeui.ttf"),
    ("FrythonSans-Bold", "C:/Windows/Fonts/segoeuib.ttf"),
    ("FrythonSans-Italic", "C:/Windows/Fonts/segoeuii.ttf"),
    ("FrythonMono", "C:/Windows/Fonts/consola.ttf"),
):
    if Path(path).exists():
        pdfmetrics.registerFont(TTFont(name, path))
        if name == "FrythonSans":
            FONT_REG = name
        elif name == "FrythonSans-Bold":
            FONT_BOLD = name
        elif name == "FrythonSans-Italic":
            FONT_ITALIC = name
        elif name == "FrythonMono":
            FONT_MONO = name

STYLE_BODY = ParagraphStyle(
    "LegalBody", fontName=FONT_REG, fontSize=9.6, leading=14.1, textColor=INK,
    alignment=TA_LEFT, spaceAfter=6.5,
)
STYLE_BULLET = ParagraphStyle(
    "LegalBullet", parent=STYLE_BODY, leftIndent=15, bulletIndent=3, spaceAfter=4.5,
)
STYLE_H2 = ParagraphStyle(
    "LegalH2", fontName=FONT_BOLD, fontSize=13.2, leading=17, textColor=NAVY,
    spaceBefore=14, spaceAfter=7, keepWithNext=1,
)
STYLE_H3 = ParagraphStyle(
    "LegalH3", fontName=FONT_BOLD, fontSize=10.5, leading=14, textColor=NAVY,
    spaceBefore=8, spaceAfter=4, keepWithNext=1,
)
STYLE_SMALL = ParagraphStyle(
    "LegalSmall", fontName=FONT_REG, fontSize=8.2, leading=11.2, textColor=MUTED,
)
STYLE_TABLE = ParagraphStyle(
    "LegalTable", fontName=FONT_REG, fontSize=7.6, leading=10, textColor=INK,
)
STYLE_TABLE_HEAD = ParagraphStyle(
    "LegalTableHead", parent=STYLE_TABLE, fontName=FONT_BOLD, textColor=colors.white,
)
STYLE_CODE = ParagraphStyle(
    "LegalCode", fontName=FONT_MONO, fontSize=7.4, leading=9.6, textColor=INK,
)
STYLE_TITLE = ParagraphStyle(
    "LegalTitle", fontName=FONT_BOLD, fontSize=23, leading=28, textColor=NAVY,
    spaceAfter=6,
)
STYLE_SUBTITLE = ParagraphStyle(
    "LegalSubtitle", fontName=FONT_REG, fontSize=10.4, leading=14.5, textColor=MUTED,
    spaceAfter=8,
)
STYLE_EYEBROW = ParagraphStyle(
    "LegalEyebrow", fontName=FONT_BOLD, fontSize=7.6, leading=10, textColor=GOLD,
    tracking=1.4, spaceAfter=5,
)


def esc(text: str) -> str:
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def slug_for(page: dict) -> str:
    return page["path"].rstrip("/").split("/")[-1]


class LegalHTML(HTMLParser):
    """Convertit le HTML des sections légales en blocs simples pour ReportLab."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.blocks: list[dict] = []
        self.links: list[tuple[str, str]] = []
        self._cur: dict | None = None
        self._buf: list[str] = []
        self._lists: list[dict] = []
        self._table_depth = 0
        self._rows: list[list[tuple[str, bool]]] = []
        self._row: list[tuple[str, bool]] | None = None
        self._cell: list[str] | None = None
        self._cell_head = False
        self._a_stack: list[bool] = []
        self._in_pre = False
        self._pre_buf: list[str] = []

    # --- helpers ---------------------------------------------------------
    def _start_block(self, kind: str, **extra):
        if self._cur is not None:
            self._finish_block()
        self._cur = {"type": kind, **extra}
        self._buf = []

    def _finish_block(self):
        if self._cur is None:
            return
        text = "".join(self._buf).strip()
        text = re.sub(r"\s+", " ", text)
        self._buf = []
        if self._cur.get("type") == "li":
            self._cur["text"] = text
            self.blocks.append(self._cur)
        elif text:
            self._cur["text"] = text
            self.blocks.append(self._cur)
        self._cur = None

    # --- parser events ---------------------------------------------------
    def handle_starttag(self, tag, attrs):
        tag = tag.lower()
        attrs = dict(attrs)
        if self._in_pre:
            if tag == "br":
                self._pre_buf.append("\n")
            return
        if tag == "pre":
            self._in_pre = True
            self._pre_buf = []
            return
        if tag == "table":
            self._table_depth += 1
            if self._table_depth == 1:
                self._rows = []
            return
        if self._table_depth:
            if tag == "tr":
                self._row = []
            elif tag in ("td", "th"):
                self._cell = []
                self._cell_head = tag == "th"
            elif tag == "br" and self._cell is not None:
                self._cell.append("<br/>")
            elif tag in ("b", "strong") and self._cell is not None:
                self._cell.append("<b>")
            elif tag in ("i", "em") and self._cell is not None:
                self._cell.append("<i>")
            elif tag == "code" and self._cell is not None:
                self._cell.append(f'<font face="{FONT_MONO}">')
            elif tag == "a" and self._cell is not None:
                href_raw = attrs.get("href", "")
                ok = href_raw.startswith("http://") or href_raw.startswith("https://")
                self._a_stack.append(ok)
                if ok:
                    href = esc(href_raw)
                    self._cell.append(f'<a href="{href}" color="#1e4f91">')
                    self.links.append((href_raw, href))
            return
        if tag in ("h2", "h3"):
            self._start_block("h3" if tag == "h3" else "h2")
        elif tag == "p":
            self._start_block("p")
        elif tag in ("ul", "ol"):
            self._lists.append({"ordered": tag == "ol", "n": 0})
        elif tag == "li":
            ordered = bool(self._lists and self._lists[-1]["ordered"])
            n = 0
            if ordered:
                self._lists[-1]["n"] += 1
                n = self._lists[-1]["n"]
            self._start_block("li", ordered=ordered, n=n)
        elif tag == "br":
            if self._cur is not None:
                self._buf.append("<br/>")
        elif tag in ("strong", "b"):
            if self._cur is not None:
                self._buf.append("<b>")
        elif tag in ("em", "i"):
            if self._cur is not None:
                self._buf.append("<i>")
        elif tag == "code":
            if self._cur is not None:
                self._buf.append(f'<font face="{FONT_MONO}" size="8.6">')
        elif tag == "a":
            if self._cur is not None:
                href_raw = attrs.get("href", "")
                ok = href_raw.startswith("http://") or href_raw.startswith("https://")
                self._a_stack.append(ok)
                if ok:
                    href = esc(href_raw)
                    self._buf.append(f'<a href="{href}" color="#1e4f91">')
                    self.links.append((href_raw, href))

    def handle_endtag(self, tag):
        tag = tag.lower()
        if self._in_pre:
            if tag == "pre":
                self._in_pre = False
                text = "".join(self._pre_buf).strip("\n")
                if text.strip():
                    self.blocks.append({"type": "pre", "text": text})
                self._pre_buf = []
            return
        if self._table_depth:
            if tag in ("td", "th"):
                if self._cell is not None and self._row is not None:
                    self._row.append(("".join(self._cell).strip(), self._cell_head))
                self._cell = None
            elif tag == "tr":
                if self._row:
                    self._rows.append(self._row)
                self._row = None
            elif tag == "table":
                self._table_depth -= 1
                if self._table_depth == 0:
                    if self._rows:
                        self.blocks.append({"type": "table", "rows": self._rows})
                    self._rows = []
            elif self._cell is not None:
                if tag in ("strong", "b"):
                    self._cell.append("</b>")
                elif tag in ("em", "i"):
                    self._cell.append("</i>")
                elif tag == "code":
                    self._cell.append("</font>")
                elif tag == "a":
                    if self._a_stack and self._a_stack.pop():
                        self._cell.append("</a>")
            return
        if tag in ("h2", "h3", "p"):
            self._finish_block()
        elif tag == "li":
            self._finish_block()
            if self._lists:
                self._lists[-1]["n"] = self._lists[-1].get("n", 0)
        elif tag in ("ul", "ol"):
            if self._lists:
                self._lists.pop()
        elif tag in ("strong", "b"):
            if self._cur is not None:
                self._buf.append("</b>")
        elif tag in ("em", "i"):
            if self._cur is not None:
                self._buf.append("</i>")
        elif tag == "code":
            if self._cur is not None:
                self._buf.append("</font>")
        elif tag == "a":
            if self._cur is not None and self._a_stack and self._a_stack.pop():
                self._buf.append("</a>")

    def handle_data(self, data):
        if self._in_pre:
            self._pre_buf.append(data)
            return
        text = data.replace("\xa0", " ")
        if self._cell is not None:
            self._cell.append(esc(text))
        elif self._cur is not None:
            self._buf.append(esc(text))


def html_to_blocks(html: str) -> tuple[list[dict], list[tuple[str, str]]]:
    parser = LegalHTML()
    parser.feed(html or "")
    parser.close()
    if parser._cur is not None:
        parser._finish_block()
    return parser.blocks, parser.links


def make_table(rows: list[list[tuple[str, bool]]], available: float) -> Table:
    header = all(cell[1] for cell in rows[0]) if rows else False
    ncols = max(len(r) for r in rows)
    norm = [r + [("", False)] * (ncols - len(r)) for r in rows]
    weights = []
    for c in range(ncols):
        longest = max(len(re.sub(r"<[^>]+>", "", row[c][0])) for row in norm)
        weights.append(max(7, min(longest, 48)))
    total = sum(weights) or 1
    widths = [available * w / total for w in weights]
    # Évite les colonnes trop étroites.
    min_w = min(46.0, available / ncols)
    for i, w in enumerate(widths):
        widths[i] = max(w, min_w)
    scale = available / sum(widths)
    widths = [w * scale for w in widths]
    data = []
    for ri, row in enumerate(norm):
        line = []
        for cell, _ in row:
            style = STYLE_TABLE_HEAD if (header and ri == 0) else STYLE_TABLE
            line.append(Paragraph(cell or "—", style))
        data.append(line)
    table = Table(data, colWidths=widths, repeatRows=1 if header else 0, hAlign="LEFT")
    commands = [
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 4),
        ("RIGHTPADDING", (0, 0), (-1, -1), 4),
        ("TOPPADDING", (0, 0), (-1, -1), 3.5),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 3.5),
        ("GRID", (0, 0), (-1, -1), 0.35, LINE),
    ]
    if header:
        commands += [("BACKGROUND", (0, 0), (-1, 0), NAVY)]
        commands += [("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, SOFT])]
    else:
        commands += [("ROWBACKGROUNDS", (0, 0), (-1, -1), [colors.white, SOFT])]
    table.setStyle(TableStyle(commands))
    return table


def blocks_to_flowables(blocks: list[dict], available: float) -> list:
    out = []
    for b in blocks:
        kind = b["type"]
        if kind == "h2":
            out.append(Paragraph(b["text"], STYLE_H2))
        elif kind == "h3":
            out.append(Paragraph(b["text"], STYLE_H3))
        elif kind == "p":
            out.append(Paragraph(b["text"], STYLE_BODY))
        elif kind == "li":
            bullet = f'{b.get("n", 0)}.' if b.get("ordered") else "•"
            out.append(Paragraph(b["text"], STYLE_BULLET, bulletText=bullet))
        elif kind == "pre":
            out.append(Spacer(1, 3))
            out.append(XPreformatted(esc(b["text"]), STYLE_CODE))
            out.append(Spacer(1, 5))
        elif kind == "table":
            out.append(Spacer(1, 3))
            out.append(make_table(b["rows"], available))
            out.append(Spacer(1, 7))
    return out


def info_box(html: str, available: float, title: str | None = None) -> Table:
    blocks, _ = html_to_blocks(html)
    flows = blocks_to_flowables(blocks, available - 22)
    if title:
        flows.insert(0, Paragraph(title, STYLE_H3))
    if not flows:
        flows = [Paragraph(" ", STYLE_BODY)]
    table = Table([[flows]], colWidths=[available], hAlign="LEFT")
    table.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), GOLD_LIGHT),
        ("BOX", (0, 0), (-1, -1), 0.6, GOLD),
        ("LEFTPADDING", (0, 0), (-1, -1), 11),
        ("RIGHTPADDING", (0, 0), (-1, -1), 11),
        ("TOPPADDING", (0, 0), (-1, -1), 9),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 9),
    ]))
    return table


class NumberedCanvas(canvas.Canvas):
    def __init__(self, *args, footer_title: str = "", show_footer: bool = True, **kwargs):
        super().__init__(*args, **kwargs)
        self._footer_title = footer_title
        self._show_footer = show_footer
        self._saved_page_states = []

    def showPage(self):
        self._saved_page_states.append(dict(self.__dict__))
        self._startPage()

    def save(self):
        total = len(self._saved_page_states)
        for state in self._saved_page_states:
            self.__dict__.update(state)
            if self._show_footer:
                self._draw_footer(total)
            super().showPage()
        super().save()

    def _draw_footer(self, total: int):
        w, h = A4
        self.saveState()
        self.setStrokeColor(LINE)
        self.setLineWidth(0.5)
        self.line(48, 40, w - 48, 40)
        self.setFont(FONT_REG, 7.4)
        self.setFillColor(MUTED)
        label = self._footer_title or "Document légal"
        if len(label) > 82:
            label = label[:79] + "…"
        self.drawString(48, 29, f"Frython · {label} · Version 2.0")
        self.drawRightString(w - 48, 29, f"Page {self._pageNumber} sur {total}")
        self.restoreState()


def story_for_page(page: dict, available: float, include_header: bool = True) -> tuple[list, list[tuple[str, str]]]:
    story: list = []
    links: list[tuple[str, str]] = []
    if include_header:
        story.append(Spacer(1, 2 * mm))
        story.append(Paragraph("FRYTHON · DOCUMENT LÉGAL", STYLE_EYEBROW))
        story.append(Paragraph(esc(page["title"]), STYLE_TITLE))
        story.append(Paragraph(esc(page["desc"]), STYLE_SUBTITLE))
        meta = (
            f"Dernière mise à jour : {DATE_FR} · Version 2.0 · "
            f"<a href=\"{SITE.rstrip('/')}/{page['path']}\" color=\"#1e4f91\">{SITE.rstrip('/')}/{page['path']}</a>"
        )
        story.append(Paragraph(meta, STYLE_SMALL))
        story.append(Spacer(1, 5))
        story.append(HRFlowable(width="100%", thickness=0.8, color=GOLD, spaceBefore=2, spaceAfter=10))
    if page.get("summary"):
        summary_blocks, summary_links = html_to_blocks(page["summary"])
        links.extend(summary_links)
        summary_flows = blocks_to_flowables(summary_blocks, available - 22)
        # Le résumé contient son propre titre h2 : on le garde dans l'encadré.
        box = Table([[summary_flows]], colWidths=[available], hAlign="LEFT")
        box.setStyle(TableStyle([
            ("BACKGROUND", (0, 0), (-1, -1), SOFT),
            ("BOX", (0, 0), (-1, -1), 0.5, LINE),
            ("LEFTPADDING", (0, 0), (-1, -1), 11),
            ("RIGHTPADDING", (0, 0), (-1, -1), 11),
            ("TOPPADDING", (0, 0), (-1, -1), 7),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
        ]))
        story.append(box)
        story.append(Spacer(1, 6))
    for sec in page["sections"]:
        story.append(Paragraph(esc(sec["title"]), STYLE_H2))
        blocks, sec_links = html_to_blocks(sec["html"])
        links.extend(sec_links)
        story.extend(blocks_to_flowables(blocks, available))
    # Liens officiels uniques.
    seen = set()
    unique_links = []
    for url, _ in links:
        if url in seen or not url.startswith("http"):
            continue
        seen.add(url)
        unique_links.append(url)
    if unique_links:
        story.append(Spacer(1, 6))
        story.append(Paragraph("Sources et liens officiels cités dans ce document", STYLE_H2))
        for url in unique_links:
            story.append(Paragraph(
                f'<a href="{esc(url)}" color="#1e4f91">{esc(url)}</a>',
                ParagraphStyle("LinkPDF", parent=STYLE_SMALL, fontSize=7.6, leading=10.4, spaceAfter=1.5),
            ))
    story.append(Spacer(1, 10))
    # Note juridique.
    note_blocks, _ = html_to_blocks(f"<p>{LEGAL_NOTE}</p>")
    note_flows = blocks_to_flowables(note_blocks, available - 22)
    note_box = Table([[note_flows]], colWidths=[available], hAlign="LEFT")
    note_box.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), GOLD_LIGHT),
        ("BOX", (0, 0), (-1, -1), 0.5, GOLD),
        ("LEFTPADDING", (0, 0), (-1, -1), 10),
        ("RIGHTPADDING", (0, 0), (-1, -1), 10),
        ("TOPPADDING", (0, 0), (-1, -1), 7),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 7),
    ]))
    story.append(note_box)
    return story, unique_links


def build_page_pdf(page: dict) -> bytes:
    buf = BytesIO()
    title = page["title"]
    doc = SimpleDocTemplate(
        buf, pagesize=A4, leftMargin=48, rightMargin=48, topMargin=50, bottomMargin=56,
        title=f"{title} — Frython", author="Arthur Godart",
        subject=f"Frython — {title} (document légal, version 2.0, {DATE_FR})",
        creator="Frython — générateur de documents légaux",
        keywords="Frython, légal, Québec, Canada, LPRPSP, LPRPDE, PIPEDA, droit",
        lang="fr-CA",
    )
    available = A4[0] - 96
    story, _ = story_for_page(page, available)
    doc.build(
        story,
        canvasmaker=lambda *a, **k: NumberedCanvas(*a, footer_title=title, show_footer=True, **k),
    )
    return buf.getvalue()


def build_cover_toc_pdf(entries: list[tuple[str, str, int]]) -> bytes:
    """Couverture + sommaire du recueil. entries = (titre, description, page de départ)."""
    buf = BytesIO()
    doc = SimpleDocTemplate(
        buf, pagesize=A4, leftMargin=54, rightMargin=54, topMargin=54, bottomMargin=54,
        title="Documents légaux — Frython", author="Arthur Godart",
        subject=f"Recueil des documents légaux de Frython — version 2.0, {DATE_FR}",
        creator="Frython — générateur de documents légaux", lang="fr-CA",
    )
    w, h = A4
    available = w - 108
    story = []
    logo = DOCS / "assets" / "img" / "logo-mark@2x.png"
    if logo.exists():
        story.append(Spacer(1, 34 * mm))
        img = Image(str(logo), width=112, height=103)
        img.hAlign = "CENTER"
        story.append(img)
        story.append(Spacer(1, 8 * mm))
    else:
        story.append(Spacer(1, 55 * mm))
    story.append(Paragraph(
        "DOCUMENTS LÉGAUX",
        ParagraphStyle("CoverEyebrow", parent=STYLE_EYEBROW, alignment=TA_CENTER, fontSize=9.5, spaceAfter=8),
    ))
    story.append(Paragraph(
        "Frython",
        ParagraphStyle("CoverTitle", parent=STYLE_TITLE, alignment=TA_CENTER, fontSize=34, leading=40, spaceAfter=4),
    ))
    story.append(Paragraph(
        "Langage de programmation français, natif et open source",
        ParagraphStyle("CoverSub", parent=STYLE_SUBTITLE, alignment=TA_CENTER, fontSize=11.5, spaceAfter=16),
    ))
    story.append(HRFlowable(width="32%", thickness=0.9, color=GOLD, hAlign="CENTER", spaceAfter=16))
    story.append(Paragraph(
        f"Recueil complet — Version 2.0 · Dernière mise à jour : {DATE_FR}",
        ParagraphStyle("CoverMeta", parent=STYLE_BODY, alignment=TA_CENTER, textColor=MUTED, fontSize=10, spaceAfter=4),
    ))
    story.append(Paragraph(
        "Éditeur : Arthur Godart · Québec, Canada",
        ParagraphStyle("CoverMeta2", parent=STYLE_SMALL, alignment=TA_CENTER, fontSize=9, spaceAfter=2),
    ))
    story.append(Paragraph(
        f'<a href="{SITE}" color="#1e4f91">{SITE}</a> · <a href="{REPO}" color="#1e4f91">{REPO}</a>',
        ParagraphStyle("CoverLink", parent=STYLE_SMALL, alignment=TA_CENTER, fontSize=8.5, spaceAfter=0),
    ))
    story.append(PageBreak())
    story.append(Paragraph("Sommaire du recueil", STYLE_TITLE))
    story.append(Paragraph(
        f"Les {len(entries)} documents ci-dessous sont reproduits intégralement dans ce PDF. "
        "Chaque document est également disponible séparément sur le site, avec un lien de téléchargement sur sa page.",
        STYLE_SUBTITLE,
    ))
    story.append(Spacer(1, 4))
    rows = [["#", "Document", "Page"]]
    for i, (title, desc, start) in enumerate(entries, start=1):
        rows.append([str(i), f"<b>{esc(title)}</b><br/><font size='7.6' color='#596579'>{esc(desc[:130])}</font>", str(start)])
    table = Table(
        [[Paragraph(c, STYLE_TABLE_HEAD if ri == 0 else STYLE_TABLE) for c in row] for ri, row in enumerate(rows)],
        colWidths=[18, available - 18 - 42, 42], repeatRows=1, hAlign="LEFT",
    )
    table.setStyle(TableStyle([
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("BACKGROUND", (0, 0), (-1, 0), NAVY),
        ("ROWBACKGROUNDS", (0, 1), (-1, -1), [colors.white, SOFT]),
        ("GRID", (0, 0), (-1, -1), 0.35, LINE),
        ("LEFTPADDING", (0, 0), (-1, -1), 5),
        ("RIGHTPADDING", (0, 0), (-1, -1), 5),
        ("TOPPADDING", (0, 0), (-1, -1), 4),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
        ("ALIGN", (2, 0), (2, -1), "CENTER"),
    ]))
    story.append(table)
    story.append(Spacer(1, 12))
    story.append(Paragraph(
        "Note : ce recueil est fourni à titre d'information juridique générale et ne constitue pas un avis juridique "
        "individualisé. Chaque document contient sa propre date de mise à jour et ses références légales.",
        STYLE_SMALL,
    ))
    doc.build(
        story,
        canvasmaker=lambda *a, **k: NumberedCanvas(*a, footer_title="Recueil des documents légaux", show_footer=True, **k),
    )
    return buf.getvalue()


def page_count(pdf_bytes: bytes) -> int:
    from pypdf import PdfReader
    return len(PdfReader(BytesIO(pdf_bytes)).pages)


def build_pdfs() -> list[Path]:
    from pypdf import PdfReader, PdfWriter

    PDF_DIR.mkdir(parents=True, exist_ok=True)
    # Nettoie d'éventuels anciens PDF pour éviter les fichiers orphelins.
    for old in PDF_DIR.glob("*.pdf"):
        old.unlink()

    outputs: list[Path] = []
    built: list[tuple[dict, bytes, str, int]] = []
    for page in PAGES:
        slug = slug_for(page)
        data = build_page_pdf(page)
        path = PDF_DIR / f"{slug}.pdf"
        path.write_bytes(data)
        outputs.append(path)
        built.append((page, data, slug, page_count(data)))

    # Recueil combiné : couverture + sommaire, puis fusion des documents.
    # La pagination du sommaire dépend du nombre de documents (une page ici).
    cover = build_cover_toc_pdf([
        (page["title"], page["desc"], 0) for page, _, _, _ in built
    ])
    # Reconstruit le sommaire avec les numéros de page réels : couverture + sommaire = 2 pages.
    entries = []
    cursor = page_count(cover) + 1
    for page, _, _, count in built:
        entries.append((page["title"], page["desc"], cursor))
        cursor += count
    cover = build_cover_toc_pdf(entries)

    writer = PdfWriter()
    cover_reader = PdfReader(BytesIO(cover))
    for p in cover_reader.pages:
        writer.add_page(p)
    writer.add_outline_item("Couverture et sommaire", 0)
    for page, data, slug, _ in built:
        start = len(writer.pages)
        writer.add_outline_item(page["title"], start)
        for p in PdfReader(BytesIO(data)).pages:
            writer.add_page(p)
    writer.add_metadata({
        "/Title": "Documents légaux — Frython",
        "/Author": "Arthur Godart",
        "/Subject": f"Recueil des documents légaux de Frython — version 2.0, {DATE_FR}",
        "/Creator": "Frython — générateur de documents légaux",
        "/Keywords": "Frython, légal, Québec, Canada, LPRPSP, LPRPDE, PIPEDA, droit",
    })
    combined = PDF_DIR / "frython-documents-legaux.pdf"
    with combined.open("wb") as f:
        writer.write(f)
    outputs.append(combined)
    return outputs


if __name__ == "__main__":
    files = build_pdfs()
    for f in files:
        print(f"PDF : {f.relative_to(DOCS.parent).as_posix()} ({page_count(f.read_bytes())} pages)")
    print(f"{len(files)} PDF générés dans {PDF_DIR.relative_to(DOCS.parent)}")
