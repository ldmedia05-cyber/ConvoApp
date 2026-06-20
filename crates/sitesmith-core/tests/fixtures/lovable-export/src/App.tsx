import heroEspresso from "./assets/hero-espresso.jpg";

export default function App() {
  return (
    <main className="hero min-h-screen bg-amber-50 text-stone-900">
      <header className="flex items-center justify-between px-8 py-6">
        <span className="text-xl font-bold">Espresso Bar</span>
      </header>

      <section className="px-8 py-16 text-center">
        <img src={heroEspresso} alt="Hero" className="mx-auto h-64 w-full object-cover" />
        <h1 className="mt-8 text-4xl font-bold">Freshly pulled, every morning</h1>
      </section>

      <section className="grid gap-6 px-8 pb-16 sm:grid-cols-3">
        <article>
          <img src="/images/menu-cortado.jpg" alt="Cortado" className="h-40 w-full object-cover" />
          <h3 className="mt-2 font-semibold">Cortado</h3>
        </article>
        <article>
          <img
            src="https://images.unsplash.com/photo-1509042239860-f550ce710b93?w=800"
            alt="Latte"
            className="h-40 w-full object-cover"
          />
          <h3 className="mt-2 font-semibold">Latte</h3>
        </article>
        <article>
          <img src="/images/menu-mocha.png" alt="Mocha" className="h-40 w-full object-cover" />
          <h3 className="mt-2 font-semibold">Mocha</h3>
        </article>
      </section>
    </main>
  );
}
