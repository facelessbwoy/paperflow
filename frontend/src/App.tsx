export default function App() {
  return (
    <main className="shell">
      <p className="eyebrow">PDF TO MARKDOWN</p>
      <h1>PaperFlow</h1>
      <p className="intro">A structure-aware PDF conversion engine. The playground will connect to the conversion API in a later milestone.</p>
      <section className="panel">
        <h2>Development preview</h2>
        <p>The project scaffold is ready. PDF upload and conversion are not implemented yet.</p>
        <code>cargo run -p paperflow-server</code>
      </section>
    </main>
  );
}
