import { useEffect, useRef, useState } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";

type Health = "checking" | "online" | "offline";
type OutputMode = "preview" | "source" | "assets";
type ExtractedAsset = { file_name: string; mime_type: string; page_number: number; byte_count: number; data_base64: string };
type ConversionResponse = { markdown: string; page_count: number; assets: ExtractedAsset[] };

function decodeBase64(value: string): Uint8Array {
  const binary = atob(value);
  return Uint8Array.from(binary, (character) => character.charCodeAt(0));
}

function crc32(bytes: Uint8Array): number {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function createZip(files: { name: string; data: Uint8Array }[]): Blob {
  const encoder = new TextEncoder();
  const localParts: Uint8Array[] = [];
  const centralParts: Uint8Array[] = [];
  let offset = 0;
  for (const file of files) {
    const safeName = file.name.split("/").filter((part) => part && part !== "." && part !== "..").join("/");
    const name = encoder.encode(safeName || "asset");
    const checksum = crc32(file.data);
    const local = new Uint8Array(30 + name.length);
    const localView = new DataView(local.buffer);
    localView.setUint32(0, 0x04034b50, true);
    localView.setUint16(4, 20, true);
    localView.setUint16(6, 0x0800, true);
    localView.setUint32(14, checksum, true);
    localView.setUint32(18, file.data.length, true);
    localView.setUint32(22, file.data.length, true);
    localView.setUint16(26, name.length, true);
    local.set(name, 30);
    localParts.push(local, file.data);

    const central = new Uint8Array(46 + name.length);
    const centralView = new DataView(central.buffer);
    centralView.setUint32(0, 0x02014b50, true);
    centralView.setUint16(4, 20, true);
    centralView.setUint16(6, 20, true);
    centralView.setUint16(8, 0x0800, true);
    centralView.setUint32(16, checksum, true);
    centralView.setUint32(20, file.data.length, true);
    centralView.setUint32(24, file.data.length, true);
    centralView.setUint16(28, name.length, true);
    centralView.setUint32(42, offset, true);
    central.set(name, 46);
    centralParts.push(central);
    offset += local.length + file.data.length;
  }
  const centralSize = centralParts.reduce((sum, part) => sum + part.length, 0);
  const end = new Uint8Array(22);
  const endView = new DataView(end.buffer);
  endView.setUint32(0, 0x06054b50, true);
  endView.setUint16(8, files.length, true);
  endView.setUint16(10, files.length, true);
  endView.setUint32(12, centralSize, true);
  endView.setUint32(16, offset, true);
  return new Blob([...localParts, ...centralParts, end], { type: "application/zip" });
}

function saveBlob(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
}

export default function App() {
  const [file, setFile] = useState<File | null>(null);
  const [dragging, setDragging] = useState(false);
  const [busy, setBusy] = useState(false);
  const [health, setHealth] = useState<Health>("checking");
  const [markdown, setMarkdown] = useState("");
  const [assets, setAssets] = useState<ExtractedAsset[]>([]);
  const [pageCount, setPageCount] = useState<number | null>(null);
  const [requestId, setRequestId] = useState("");
  const [error, setError] = useState("");
  const [elapsed, setElapsed] = useState<number | null>(null);
  const [outputMode, setOutputMode] = useState<OutputMode>("preview");
  const [qualityWarning, setQualityWarning] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let active = true;
    fetch("/health")
      .then((response) => {
        if (!response.ok) throw new Error("Health check failed");
        if (active) setHealth("online");
      })
      .catch(() => active && setHealth("offline"));
    return () => { active = false; };
  }, []);

  function chooseFile(candidate?: File) {
    if (!candidate) return;
    setError("");
    setMarkdown("");
    setAssets([]);
    setPageCount(null);
    setRequestId("");
    setElapsed(null);
    setQualityWarning("");
    if (candidate.type !== "application/pdf" && !candidate.name.toLowerCase().endsWith(".pdf")) {
      setFile(null);
      setError("Choose a PDF file to continue.");
      return;
    }
    if (candidate.size > 25 * 1024 * 1024) {
      setFile(null);
      setError("This file is larger than the 25 MB upload limit.");
      return;
    }
    setFile(candidate);
  }

  async function convert() {
    if (!file || busy) return;
    setBusy(true);
    setError("");
    setMarkdown("");
    setAssets([]);
    setPageCount(null);
    setRequestId("");
    setQualityWarning("");
    const started = performance.now();
    try {
      const response = await fetch("/api/convert", {
        method: "POST",
        headers: { "Content-Type": "application/pdf" },
        body: file,
      });
      const id = response.headers.get("x-request-id") ?? response.headers.get("rndr-id") ?? "";
      if (id) setRequestId(id);
      if (!response.ok) {
        const message = await response.text();
        throw new Error(message || `Conversion failed (HTTP ${response.status}).`);
      }
      const result = await response.json() as ConversionResponse;
      const pages = Number(result.page_count ?? response.headers.get("x-paperflow-page-count") ?? 0);
      setMarkdown(result.markdown);
      setAssets(result.assets ?? []);
      setPageCount(pages);
      setQualityWarning(response.headers.get("x-paperflow-warning") ?? (pages > 0 && result.markdown.trim().length < pages * 10
        ? "Very little text was extracted for this page count. This may be a scanned PDF or an extraction-quality issue."
        : ""));
      setElapsed(Math.round(performance.now() - started));
      setOutputMode("preview");
    } catch (cause) {
      setElapsed(Math.round(performance.now() - started));
      setError(cause instanceof Error ? cause.message : "An unexpected error occurred.");
    } finally {
      setBusy(false);
    }
  }

  async function copyMarkdown() {
    await navigator.clipboard.writeText(markdown);
  }

  function downloadOutput() {
    const baseName = file?.name.replace(/\.pdf$/i, "") || "paperflow-output";
    if (assets.length > 0) {
      const files = [
        { name: `${baseName}.md`, data: new TextEncoder().encode(markdown) },
        ...assets.map((asset) => ({ name: asset.file_name, data: decodeBase64(asset.data_base64) })),
      ];
      saveBlob(createZip(files), `${baseName}.zip`);
      return;
    }
    saveBlob(new Blob([markdown], { type: "text/markdown;charset=utf-8" }), `${baseName}.md`);
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <a className="brand" href="/" aria-label="PaperFlow home"><span className="brand-mark">P</span> paperflow</a>
        <div className={`health-pill ${health}`}><span />{health === "checking" ? "Checking engine" : health === "online" ? "Engine online" : "Engine unavailable"}</div>
      </header>

      <main className="main">
        <section className="hero">
          <p className="eyebrow">DOCUMENT STRUCTURE LAB · EARLY ACCESS</p>
          <h1>PDF in.<br /><span>Structure out.</span></h1>
          <p className="intro">Put PaperFlow through its paces. Upload a searchable PDF and inspect the Markdown produced by the current extraction engine.</p>
        </section>

        <section className="workspace">
          <div className="section-heading"><div><p className="eyebrow">01 / SOURCE DOCUMENT</p><h2>Choose a PDF</h2></div><span className="limit">MAX 25 MB</span></div>
          <div
            className={`dropzone ${dragging ? "dragging" : ""} ${file ? "has-file" : ""}`}
            onDragOver={(event) => { event.preventDefault(); setDragging(true); }}
            onDragLeave={() => setDragging(false)}
            onDrop={(event) => { event.preventDefault(); setDragging(false); chooseFile(event.dataTransfer.files[0]); }}
            onClick={() => inputRef.current?.click()}
            role="button"
            tabIndex={0}
            onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") inputRef.current?.click(); }}
          >
            <input ref={inputRef} type="file" accept="application/pdf,.pdf" hidden onChange={(event) => chooseFile(event.target.files?.[0])} />
            <div className="upload-icon">↑</div>
            {file ? <><strong>{file.name}</strong><span>{(file.size / 1024 / 1024).toFixed(2)} MB · Ready to convert</span></> : <><strong>Drop your PDF here</strong><span>or click to browse your files</span></>}
          </div>
          <div className="upload-foot"><span>Searchable PDFs work best right now.</span><button className="text-button" onClick={() => { setFile(null); setMarkdown(""); setAssets([]); setError(""); setQualityWarning(""); }}>Clear selection</button></div>
          <button className="convert-button" disabled={!file || busy || health !== "online"} onClick={convert}>{busy ? <><span className="spinner" /> Converting document…</> : "Convert to Markdown"} <span>↗</span></button>
          {error && <div className="error-box" role="alert">{error}{requestId && <small>Reference: {requestId}</small>}</div>}
        </section>

        {(markdown || busy || elapsed !== null) && <section className="results">
          <div className="section-heading"><div><p className="eyebrow">02 / ENGINE OUTPUT</p><h2>Conversion result</h2></div>{markdown && <div className="result-actions"><button onClick={copyMarkdown}>Copy Markdown</button><button onClick={downloadOutput}>{assets.length > 0 ? "Download ZIP" : "Download .md"}</button></div>}</div>
          {busy ? <div className="loading-state"><span className="spinner dark" /> Analysing text, layout and typography…</div> : markdown ? <>
            <div className="metrics"><div><strong>{pageCount}</strong><span>Pages</span></div><div><strong>{(markdown.length / 1000).toFixed(1)}k</strong><span>Characters</span></div><div><strong>{elapsed} ms</strong><span>Elapsed</span></div></div>
            {qualityWarning && <div className="quality-warning" role="status"><strong>Extraction quality warning</strong><span>{qualityWarning}</span></div>}
            <div className="output-toolbar">
              <div className="mode-switch" role="tablist" aria-label="Output view">
                <button role="tab" aria-selected={outputMode === "preview"} className={outputMode === "preview" ? "active" : ""} onClick={() => setOutputMode("preview")}>Preview</button>
                <button role="tab" aria-selected={outputMode === "source"} className={outputMode === "source" ? "active" : ""} onClick={() => setOutputMode("source")}>Markdown source</button>
                <button role="tab" aria-selected={outputMode === "assets"} className={outputMode === "assets" ? "active" : ""} onClick={() => setOutputMode("assets")}>Assets ({assets.length})</button>
              </div>
              <span>{outputMode === "preview" ? "Rendered document" : outputMode === "source" ? "Raw Markdown" : "Extracted files"}</span>
            </div>
            {outputMode === "preview"
              ? <article className="markdown-preview"><ReactMarkdown remarkPlugins={[remarkGfm]}>{markdown}</ReactMarkdown></article>
              : outputMode === "source"
                ? <pre className="markdown-output">{markdown}</pre>
                : assets.length > 0
                  ? <div className="asset-grid">{assets.map((asset) => <article className="asset-card" key={`${asset.file_name}-${asset.page_number}`}><img src={`data:${asset.mime_type};base64,${asset.data_base64}`} alt={asset.file_name} loading="lazy" /><div><strong>{asset.file_name.split("/").pop()}</strong><span>Page {asset.page_number} · {asset.mime_type} · {(asset.byte_count / 1024).toFixed(1)} KB</span></div></article>)}</div>
                  : <div className="empty-assets"><strong>No extracted assets</strong><span>This PDF did not contain any images that PaperFlow could extract.</span></div>}
            {requestId && <p className="trace-id">Trace ID <code>{requestId}</code> · Share this ID when reporting a conversion issue.</p>}
          </> : null}
        </section>}

        <section className="notes">
          <div><span className="note-index">A</span><div><strong>Experimental engine</strong><p>Heading detection and reading order are early heuristics. Unexpected output is useful feedback.</p></div></div>
          <div><span className="note-index">B</span><div><strong>Privacy-conscious diagnostics</strong><p>PaperFlow records request IDs, timing, file size and conversion outcomes—not uploaded PDF contents or extracted text. Please use non-sensitive test documents.</p></div></div>
        </section>
      </main>
      <footer><span>PaperFlow · Built for structure, not just text.</span><span>Early testing build</span></footer>
    </div>
  );
}
