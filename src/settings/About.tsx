import { api } from "../api";

export function About({ version }: { version: string }) {
  return (
    <>
      <header><div><h1>Trackpad Controls</h1><p className="muted">Version {version}</p></div></header>
      <section className="card">
        <p>Free and open source, under the MIT license.</p>
        <p>
          It never goes online. Your touches are read as they happen and never saved, and your
          layouts and shapes stay on this Mac. That also means it can’t tell you about new
          versions, so look for them on GitHub.
        </p>
        <div className="row"><button onClick={() => void api.openReleases()}>See Releases on GitHub</button></div>
      </section>
    </>
  );
}
