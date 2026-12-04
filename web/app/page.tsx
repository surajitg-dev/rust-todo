"use client";

import { FormEvent, useCallback, useEffect, useMemo, useState } from "react";

type Todo = { task: string; completed: boolean; createdOn: string; completedOn: string | null };
const API = (process.env.NEXT_PUBLIC_API_URL || "http://localhost:3001").replace(/\/$/, "");

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${API}${path}`, {
    ...init,
    headers: { "Content-Type": "application/json", ...init?.headers },
  });
  if (!response.ok) throw new Error(await response.text() || `Request failed (${response.status})`);
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}

export default function Home() {
  const [lists, setLists] = useState<string[]>([]);
  const [activeList, setActiveList] = useState("");
  const [todos, setTodos] = useState<Todo[]>([]);
  const [task, setTask] = useState("");
  const [newList, setNewList] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  const refreshLists = useCallback(async (preferred?: string) => {
    const names = await request<string[]>("/api/lists");
    setLists(names);
    const selected = preferred && names.includes(preferred) ? preferred : (activeList && names.includes(activeList) ? activeList : names[0] || "");
    setActiveList(selected);
    return selected;
  }, [activeList]);

  const refreshTodos = useCallback(async (list: string) => {
    if (!list) { setTodos([]); return; }
    setTodos(await request<Todo[]>(`/api/lists/${encodeURIComponent(list)}/todos`));
  }, []);

  useEffect(() => {
    let live = true;
    (async () => {
      try {
        const names = await request<string[]>("/api/lists");
        if (!live) return;
        setLists(names);
        const selected = names[0] || "";
        setActiveList(selected);
        if (selected) setTodos(await request<Todo[]>(`/api/lists/${encodeURIComponent(selected)}/todos`));
      } catch (e) { if (live) setError(e instanceof Error ? e.message : "Unable to connect to the API"); }
      finally { if (live) setLoading(false); }
    })();
    return () => { live = false; };
  }, []);

  const remaining = useMemo(() => todos.filter((todo) => !todo.completed).length, [todos]);

  async function addTask(event: FormEvent) {
    event.preventDefault();
    if (!task.trim() || !activeList) return;
    setError("");
    try {
      await request<Todo>(`/api/lists/${encodeURIComponent(activeList)}/todos`, { method: "POST", body: JSON.stringify({ task }) });
      setTask(""); await refreshTodos(activeList);
    } catch (e) { setError(e instanceof Error ? e.message : "Unable to add task"); }
  }

  async function createList(event: FormEvent) {
    event.preventDefault();
    if (!newList.trim()) return;
    setError("");
    try {
      await request<void>("/api/lists", { method: "POST", body: JSON.stringify({ name: newList }) });
      const created = newList.trim(); setNewList("");
      const selected = await refreshLists(created); await refreshTodos(selected);
    } catch (e) { setError(e instanceof Error ? e.message : "Unable to create list"); }
  }

  async function toggle(index: number, completed: boolean) {
    setError("");
    try {
      await request<Todo>(`/api/lists/${encodeURIComponent(activeList)}/todos/${index}`, { method: "PATCH", body: JSON.stringify({ completed }) });
      await refreshTodos(activeList);
    } catch (e) { setError(e instanceof Error ? e.message : "Unable to update task"); }
  }

  async function remove(index: number) {
    setError("");
    try {
      await request<void>(`/api/lists/${encodeURIComponent(activeList)}/todos/${index}`, { method: "DELETE" });
      await refreshTodos(activeList);
    } catch (e) { setError(e instanceof Error ? e.message : "Unable to delete task"); }
  }

  async function chooseList(name: string) {
    setActiveList(name); setError("");
    try { await refreshTodos(name); }
    catch (e) { setError(e instanceof Error ? e.message : "Unable to load list"); }
  }

  return (
    <>
      <nav className="navbar navbar-expand border-bottom">
        <div className="container py-1">
          <a className="navbar-brand fw-bold mb-0" href="#"><span className="brand-mark">✓</span>daylist</a>
          <span className="navbar-text small text-secondary ms-auto">A little more focus, every day</span>
        </div>
      </nav>
      <main className="container py-5" style={{ maxWidth: 850 }}>
        <div className="mb-4">
          <p className="text-uppercase fw-bold small mb-2" style={{ color: "var(--accent)", letterSpacing: ".12em" }}>Your workspace</p>
          <h1 className="display-6 fw-bold mb-2">Make room for what matters.</h1>
          <p className="text-secondary mb-0">Keep your tasks organized in named lists.</p>
        </div>

        {error && <div className="alert alert-danger" role="alert">{error}</div>}

        <div className="row g-4">
          <aside className="col-md-4">
            <div className="card todo-card p-3">
              <div className="d-flex align-items-center justify-content-between mb-3">
                <h2 className="h6 fw-bold mb-0">My lists</h2><span className="badge text-bg-light">{lists.length}</span>
              </div>
              <div className="d-grid gap-2 mb-3">
                {lists.map((name) => <button key={name} onClick={() => chooseList(name)} className={`btn text-start list-chip ${activeList === name ? "btn-primary" : "btn-light"}`}>{name}</button>)}
                {!lists.length && <p className="small text-secondary mb-1">Create your first list below.</p>}
              </div>
              <form onSubmit={createList} className="d-flex gap-2">
                <input className="form-control form-control-sm" aria-label="New list name" placeholder="New list name" value={newList} onChange={(e) => setNewList(e.target.value)} />
                <button className="btn btn-outline-primary btn-sm" type="submit" aria-label="Create list">+</button>
              </form>
            </div>
          </aside>

          <section className="col-md-8">
            <div className="card todo-card p-4 p-lg-5">
              <div className="d-flex align-items-start justify-content-between mb-4">
                <div><h2 className="h3 fw-bold mb-1">{activeList || "Start a list"}</h2><p className="text-secondary mb-0">{remaining} task{remaining === 1 ? "" : "s"} left to do</p></div>
                <span className="badge text-bg-light list-chip px-3 py-2">{todos.length} total</span>
              </div>
              {activeList && <form onSubmit={addTask} className="input-group mb-4">
                <input className="form-control" placeholder="What needs to get done?" aria-label="Task" value={task} onChange={(e) => setTask(e.target.value)} />
                <button className="btn btn-primary px-4" type="submit">Add task</button>
              </form>}
              {loading ? <div className="text-center text-secondary py-5">Loading your tasks…</div> : todos.length === 0 ? (
                <div className="text-center py-5"><div className="fs-1 mb-2">✦</div><h3 className="h6 fw-bold">Nothing on your list yet</h3><p className="text-secondary small mb-0">Add a task above and get started.</p></div>
              ) : <div>
                {todos.map((todo, index) => <div className="todo-row d-flex align-items-center gap-3 py-3" key={`${todo.createdOn}-${index}`}>
                  <input className="form-check-input mt-0" type="checkbox" checked={todo.completed} onChange={(e) => toggle(index, e.target.checked)} aria-label={`Mark ${todo.task} ${todo.completed ? "incomplete" : "complete"}`} />
                  <div className="flex-grow-1"><div className={todo.completed ? "task-done" : "fw-medium"}>{todo.task}</div><div className="small text-secondary mt-1">Added {todo.createdOn}</div></div>
                  <button className="btn btn-sm btn-link text-secondary text-decoration-none" onClick={() => remove(index)} aria-label={`Delete ${todo.task}`}>Delete</button>
                </div>)}
              </div>}
            </div>
          </section>
        </div>
        <footer className="text-center small text-secondary mt-4">Your tasks are saved locally by the Rust API.</footer>
      </main>
    </>
  );
}
