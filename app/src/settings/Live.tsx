import { createContext, type ReactNode, useCallback, useContext, useState } from "react";
import { Text } from "./parts";

type Tell = (said: string) => void;

const Told = createContext<Tell>(() => {});

/// Tells a screen reader what changed without moving focus, as «Google Chrome, 2 of 5».
export const useTell = () => useContext(Told);

/// Mounted once, from the start: a region that arrives with its text already in is often not read.
export default function Live({ children }: { children: ReactNode }) {
  const [{ said, turn }, setSaid] = useState({ said: "", turn: 0 });
  const tell = useCallback<Tell>((next) => {
    setSaid((was) => ({ said: next, turn: was.turn + 1 }));
  }, []);
  return (
    <Told value={tell}>
      {children}
      <div role="status" className="sr-only top-0 left-0">
        {/* A new node each time, so the same words said twice are read twice. */}
        <Text as="span" kind="note" key={turn}>
          {said}
        </Text>
      </div>
    </Told>
  );
}
