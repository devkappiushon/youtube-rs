import React from "react";
import {
  registerRoot,
  Composition,
  AbsoluteFill,
  useCurrentFrame,
  useVideoConfig,
  Img,
  staticFile,
} from "remotion";
const orange = "#ff7445",
  cream = "#fff6e8",
  ink = "#10121a",
  gray = "#9fa2b4";
const clamp = (x) => Math.min(1, Math.max(0, x)),
  ease = (x) => 1 - (1 - clamp(x)) ** 4;
const flex = { display: "flex", alignItems: "center" },
  center = { ...flex, justifyContent: "center" },
  abs = { position: "absolute" };
const palettes = [
  ["#5f305f", "#ff7745", "#ffcf72", "#ff9c53", "#e25034", "#7a2746", "#2b1738"],
  ["#21398a", "#548be3", "#9df2eb", "#55adae", "#247a96", "#214579", "#151d49"],
  ["#62268d", "#e061a9", "#ffc087", "#fe718a", "#c14c8c", "#652f80", "#301e56"],
  ["#004c64", "#4db5ab", "#f7edb0", "#88cb9c", "#317e86", "#195367", "#12263c"],
];
function Vista({ n = 0, t = 0 }) {
  const p = palettes[n % 4],
    id = "sky" + n;
  return (
    <svg
      width="100%"
      height="100%"
      viewBox="0 0 900 510"
      preserveAspectRatio="xMidYMid slice"
      style={{ display: "block" }}
    >
      <defs>
        <linearGradient id={id} x2="0" y2="1">
          <stop stopColor={p[0]} />
          <stop offset=".6" stopColor={p[1]} />
          <stop offset="1" stopColor={p[2]} />
        </linearGradient>
      </defs>
      <rect width="900" height="510" fill={"url(#" + id + ")"} />
      <circle
        cx={460 + 70 * Math.sin(n)}
        cy={185 + 18 * Math.cos(t)}
        r={91 - (n % 3) * 14}
        fill={p[2]}
      />
      {Array.from({ length: 4 }, (_, j) => (
        <path
          key={j}
          fill={p[3 + j]}
          d={
            Array.from({ length: 101 }, (_, i) => {
              const x = i * 9,
                k = x + t * (j + 1) * 12 + n * 115 + j * 168;
              return (
                (i ? "L" : "M") +
                x +
                " " +
                (252 +
                  j * 65 +
                  60 * Math.sin(k / 134) +
                  32 * Math.cos(k / 59) +
                  12 * Math.cos(k / 26) +
                  5 * Math.sin(k / 8))
              );
            }).join(" ") + "V520H0Z"
          }
        />
      ))}
      {[0, 1, 2].map((i) => (
        <path
          key={i}
          transform={`translate(${362 + 28 * i + 22 * t} ${113 - 13 * i + Math.sin(3 * t + i) * 5}) scale(.7)`}
          d="M-13 -5 Q-3 -5 0 2 Q3 -6 13 -5"
          fill="none"
          stroke={ink}
          strokeWidth="3"
        />
      ))}
    </svg>
  );
}
function Mark({ s = 60 }) {
  return <Img src={staticFile("mark.svg")} style={{ width: s, height: s }} />;
}
function Record({ t, s = 390 }) {
  return (
    <div
      style={{
        width: s,
        height: s,
        borderRadius: "50%",
        ...center,
        background:
          "linear-gradient(45deg,#0000 30%,#ffffff24,#0000 70%),repeating-radial-gradient(#13141a 0px,#272936 2px,#0d0f18 5px)",
        border: "2px solid #49474b",
        boxShadow: "0 25px 45px #0007",
      }}
    >
      <div
        style={{
          ...center,
          background: orange,
          width: "39%",
          height: "39%",
          borderRadius: "50%",
          transform: "rotate(" + t * 110 + "deg)",
          position: "relative",
        }}
      >
        <div
          style={{
            ...abs,
            top: "10%",
            fontWeight: 800,
            fontSize: s * 0.052,
            color: ink,
          }}
        >
          Rsht
        </div>
        <div
          style={{
            background: ink,
            width: "10%",
            height: "10%",
            borderRadius: "50%",
          }}
        />
      </div>
    </div>
  );
}
const titles = [
  "After the sun",
  "Under blue skies",
  "Night drive",
  "The quiet coast",
  "First light",
  "Over the valley",
];
function Player({ t, n = 0 }) {
  return (
    <div
      style={{
        position: "relative",
        height: "100%",
        overflow: "hidden",
        borderRadius: 14,
      }}
    >
      <Vista t={t} n={n} />
      <div
        style={{
          ...abs,
          bottom: 0,
          left: 0,
          right: 0,
          padding: 18,
          background: "linear-gradient(transparent,#000b)",
        }}
      >
        <div style={{ height: 5, background: "#ffffff44", marginBottom: 10 }}>
          <div
            style={{ background: orange, width: 22 + t * 4 + "%", height: 5 }}
          />
        </div>
        ❚❚　 0:{14 + Math.floor(t)} / 1:05{" "}
        <span style={{ float: "right" }}>CC　　 ⚙　　 ⛶</span>
      </div>
    </div>
  );
}
function Screen({ scene, t }) {
  const music = scene === 2,
    short = scene === 3,
    mini = scene === 4;
  return (
    <div
      style={{
        width: 1100,
        height: 680,
        background:
          "radial-gradient(ellipse at top right," +
          (music ? "#492237" : "#32202a") +
          ",#100f17 80%)",
        borderRadius: 28,
        border: "2px solid #ffffff32",
        overflow: "hidden",
        position: "relative",
        boxShadow: "0 35px 60px #0008",
        fontSize: 18,
      }}
    >
      <div style={{ ...flex, height: 82, padding: "0 27px", gap: 18 }}>
        <span>☰</span>
        <Mark s={40} />
        <b style={{ fontSize: 27 }}>{music ? "Music" : "Rsht"}</b>
        <div
          style={{
            width: 500,
            margin: "auto",
            borderRadius: 32,
            background: "#fff1",
            padding: "13px 25px",
            color: "#b6afbd",
          }}
        >
          ⌕　 Search {music ? "songs, albums, artists" : "YouTube"}
        </div>
        <div
          style={{
            borderRadius: 30,
            background: "#aa4974",
            padding: "10px 15px",
          }}
        >
          R
        </div>
      </div>
      <div style={{ ...flex, alignItems: "start" }}>
        <div style={{ width: 207, padding: 14 }}>
          {(music
            ? ["Home", "Explore", "Library", "Listen together"]
            : [
                "Home",
                "Shorts",
                "History",
                "Playlists",
                "Watch later",
                "Downloads",
              ]
          ).map((x, i) => (
            <div
              key={x}
              style={{
                padding: "15px 17px",
                borderRadius: 12,
                background: i === +short ? "#ffffff19" : "transparent",
              }}
            >
              {x}
            </div>
          ))}
          <div style={{ ...abs, bottom: 35, left: 30, color: "#f9b297" }}>
            {music ? "Switch to YouTube" : "Switch to Music"}
          </div>
        </div>
        <div style={{ width: 867, position: "relative" }}>
          {music ? (
            <>
              <h2>Song mixes</h2>
              {titles.slice(0, 3).map((title, i) => (
                <div
                  key={i}
                  style={{
                    ...flex,
                    gap: 22,
                    height: 96,
                    background: i === 0 ? "#ffffff12" : "",
                    paddingLeft: 12,
                    borderRadius: 12,
                  }}
                >
                  <div
                    style={{
                      width: 70,
                      height: 70,
                      overflow: "hidden",
                      borderRadius: 9,
                    }}
                  >
                    <Vista n={i} />
                  </div>
                  <span>{title}</span>
                  {!i && <Bars t={t} />}
                </div>
              ))}
              <div style={{ ...abs, right: 40, top: 15 }}>
                <Record t={t} />
              </div>
              <div
                style={{
                  ...abs,
                  top: 475,
                  width: 850,
                  ...flex,
                  justifyContent: "space-between",
                  borderTop: "4px solid " + orange,
                  paddingTop: 30,
                  fontSize: 23,
                }}
              >
                <b>After the sun</b>
                <span>◀◀　　 ❚❚　　 ▶▶</span>
                <Bars t={t} />
              </div>
            </>
          ) : short ? (
            <>
              <div
                style={{
                  width: 318,
                  height: 565,
                  margin: "auto",
                  overflow: "hidden",
                  borderRadius: 19,
                }}
              >
                {[1, 0, 2].map((n, i) => (
                  <div
                    key={n}
                    style={{
                      height: 565,
                      transform:
                        "translateY(" +
                        -565 *
                          (ease((t - 1.1) / 0.55) + ease((t - 2.6) / 0.55)) +
                        "px)",
                    }}
                  >
                    <Vista n={n} t={t} />
                  </div>
                ))}
              </div>
              <div
                style={{ ...abs, top: 130, right: 170, textAlign: "center" }}
              >
                {["♡", "☵", "＋", "↗"].map((v, i) => (
                  <div
                    key={v}
                    style={{
                      ...center,
                      borderRadius: 50,
                      width: 63,
                      height: 63,
                      fontSize: 30,
                      background: "#ffffff1c",
                      marginTop: 23,
                    }}
                  >
                    {v}
                  </div>
                ))}
              </div>
              <div style={{ ...abs, bottom: 36, left: 12, width: 235 }}>
                <b>{titles[t < 1.3 ? 1 : t < 2.8 ? 0 : 2]}</b>
                <p style={{ color: gray }}>@scenic</p>
              </div>
            </>
          ) : (
            <>
              <div style={{ display: "flex", gap: 12, margin: "10px 0 26px" }}>
                {["All", "Music", "Travel", "Live", "Gaming", "Films"].map(
                  (v, i) => (
                    <b
                      key={v}
                      style={{
                        background: i ? "#fff1" : orange,
                        padding: "9px 19px",
                        borderRadius: 30,
                      }}
                    >
                      {v}
                    </b>
                  ),
                )}
              </div>
              <div
                style={{
                  display: "grid",
                  gridTemplateColumns: "repeat(2,1fr)",
                  gap: 21,
                }}
              >
                {titles.map((x, i) => (
                  <div key={x}>
                    <div
                      style={{
                        height: 211,
                        borderRadius: 15,
                        overflow: "hidden",
                        marginBottom: 10,
                      }}
                    >
                      <Vista n={i} t={i ? 0 : t} />
                    </div>
                    <b>{x}</b>
                  </div>
                ))}
              </div>
              {!mini && (
                <div
                  style={{
                    ...abs,
                    left: -154 * ease((t - 1.3) / 0.7),
                    top: 75 - 96 * ease((t - 1.3) / 0.7),
                    transformOrigin: "top left",
                    transform:
                      "scale(" + (0.484 + 0.677 * ease((t - 1.3) / 0.7)) + ")",
                    width: 852,
                    height: 480,
                    boxShadow: "0 0 0 1000px #100f17",
                    opacity: clamp((t - 1.3) * 10),
                  }}
                >
                  <Player t={t} />
                </div>
              )}
            </>
          )}
        </div>
      </div>
      {mini && (
        <div
          style={{
            ...abs,
            right: 28,
            bottom: 25,
            width: 850,
            height: 532,
            background: "#17171f",
            padding: 9,
            borderRadius: 22,
            boxShadow: "0 8px 50px black",
            transformOrigin: "bottom right",
            transform: "scale(" + (1 - 0.504 * ease((t - 0.35) / 0.85)) + ")",
          }}
        >
          <div style={{ height: 464 }}>
            <Player n={3} t={t} />
          </div>
          <div style={{ padding: 13, fontSize: 24 }}>
            The quiet coast　　　　　　　　　↗　 ×
          </div>
        </div>
      )}
    </div>
  );
}
function Bars({ t }) {
  return (
    <div style={{ ...center, gap: 4, height: 40 }}>
      {Array.from({ length: 13 }, (_, i) => (
        <div
          key={i}
          style={{
            width: 4,
            height: 21 + 16 * Math.sin(i * 5 + t * 9),
            background: orange,
            borderRadius: 6,
          }}
        />
      ))}
    </div>
  );
}
const times = [0, 4, 9, 14, 18, 22, 27, 31, 35];
const titlesBig = [
  "",
  "Press play.",
  "Switch to Music.",
  "Scroll Shorts.",
  "Keep watching.",
  "Stay in control.",
  "One app.",
  "",
];
const sub = [
  "",
  "Browse your feed and open a video.",
  "Jump from videos to your library.",
  "Move between clips with ↑ and ↓.",
  "Browse with picture-in-picture.",
  "Keyboard shortcuts",
  "Windows   /   macOS   /   Linux",
  "",
];
function Capture({ clip, t, wide }) {
  const frame = Math.min(119, Math.round(t * 24));
  // Scale the outer frame as a unit. The recording itself never zooms or pans.
  const width = wide ? 1224 : 1010;
  return (
    <div style={{
      position: "relative", width, aspectRatio: "1882 / 1006",
      borderRadius: 18, overflow: "hidden",
      boxShadow: "0 28px 78px #0009", background: ink,
    }}>
      <Img
        src={staticFile(clip + "-" + String(frame).padStart(3, "0") + ".jpg")}
        style={{ display: "block", width: "100%", height: "100%", objectFit: "contain" }}
      />
      <div style={{ ...abs, inset: 0, borderRadius: 18, border: "2px solid #ffffff27" }} />
    </div>
  );
}
const cuts = [0,3,8,11,16,18,23,26,30];
function Trailer({ hybrid = false }) {
  const { width: w, height: h, fps } = useVideoConfig(),
    time = useCurrentFrame() / fps;
  const timeline = hybrid ? cuts : times;
  const index = timeline.findLastIndex((x) => x <= time),
    scene = hybrid ? [0,1,3,4,5,2,6,7][index] : index,
    t = time - timeline[index],
    left = timeline[index + 1] - time;
  const clip = hybrid && ({1:"feed", 4:"mini", 2:"music"})[scene];
  const tall = h > w,
    wide = w > h,
    sz = Math.min(w, h),
    start = ease(t / 0.65),
    end = clamp(left / 0.25),
    show = scene > 0 && scene < 5;
  const glow = scene === 2 ? "#612e54" : scene === 3 ? "#173858" : "#622c27";
  const mid = (y, style = {}) => ({
    ...abs,
    left: "50%",
    top: y,
    transform: "translate(-50%,-50%)",
    whiteSpace: "nowrap",
    ...style,
  });
  const key = hybrid ? 2 : Math.min(2, Math.floor(t / 1.67));
  return (
    <AbsoluteFill
      style={{
        fontFamily: "Inter, sans-serif",
        background: ink,
        color: cream,
        overflow: "hidden",
      }}
    >
      <style>
        {[400, 800]
          .map(
            (n, i) =>
              "@font-face{font-family:Inter;font-weight:" +
              n +
              ";src:url(" +
              staticFile("inter_" + (i ? "extrabold" : "regular") + ".woff2") +
              ")}",
          )
          .join("")}
      </style>
      <AbsoluteFill
        style={{
          background: `radial-gradient(ellipse at ${46 + 15 * Math.sin(time * 0.5)}% 53%,${glow},#0c0d13 72%)`,
        }}
      />
      {Array.from({ length: 8 }, (_, i) => (
        <div
          key={i}
          style={{
            ...mid("50%"),
            borderRadius: "50%",
            border: "2px solid #ffb69916",
            width: sz * (0.48 + i * 0.18 + (time % 2) * 0.09),
            height: sz * (0.48 + i * 0.18 + (time % 2) * 0.09),
            opacity: 1 - i * 0.09,
          }}
        />
      ))}
      <AbsoluteFill
        style={{
          opacity: Math.min(clamp(t * 6), end),
          transform:
            "translateY(" + ((1 - start) * 75 - (1 - end) * 30) + "px)",
        }}
      >
        {scene > 0 && scene < 7 && (
          <div
            style={{
              ...abs,
              left: 60,
              top: tall ? 136 : 44,
              ...flex,
              gap: 14,
              fontSize: 36,
              fontWeight: 800,
            }}
          >
            <Mark s={55} />
            Rsht
          </div>
        )}
        {scene === 0 || scene === 7 ? (
          <div style={{ ...mid("50%"), textAlign: "center" }}>
            <div
              style={{
                transform:
                  "scale(" +
                  (0.6 + 0.4 * start) +
                  ") rotate(" +
                  -22 * (1 - start) +
                  "deg)",
              }}
            >
              <Mark s={245} />
            </div>
            <div
              style={{
                fontSize: tall ? 150 : 165,
                fontWeight: 800,
                letterSpacing: "-.07em",
                opacity: ease((t - 0.22) / 0.45),
              }}
            >
              {scene ? "Rsht" : "Meet Rsht"}
              <span style={{ color: orange }}>.</span>
            </div>
            <div
              style={{
                fontSize: wide ? 49 : 40,
                marginTop: 26,
                opacity: ease((t - 0.63) / 0.45),
              }}
            >
              {scene
                ? "Free. Open source. Built with Rust."
                : "Video, Shorts and music on desktop."}
            </div>
            {!!scene && (
              <div style={{ fontSize: 32, color: orange, marginTop: 52 }}>
                {hybrid ? "youtube-rs.gettarane.workers.dev" : "github.com/manish0467/youtube-rs"}
              </div>
            )}
          </div>
        ) : (
          <>
            <div
              style={{
                ...mid(
                  show ? (tall ? "28%" : "17%") : scene === 5 ? "28%" : "45%",
                ),
                fontSize: scene === 6 ? sz * 0.157 : wide ? 92 : 79,
                fontWeight: 800,
                letterSpacing: "-.055em",
              }}
            >
              {hybrid ? ({1:"Find your next watch",2:"Explore Music",5:"Switch to Music"})[scene] ?? titlesBig[scene].slice(0,-1) : titlesBig[scene].slice(0,-1)}
              <span style={{ color: orange }}>.</span>
            </div>
            {show && (
              <>
                <div
                  style={{
                    ...mid(tall ? "35%" : "25%"),
                    fontSize: wide ? 35 : 32,
                    color: "#d7ccd3",
                  }}
                >
                  {hybrid && scene === 1 ? "Browse videos and Shorts in one feed." : hybrid && scene === 2 ? "From song mixes to new releases." : sub[scene]}
                </div>
                <div
                  style={{
                    ...mid(tall ? "57%" : "63%"),
                    transform: `translate(-50%,-50%) scale(${(wide ? 0.975 : 0.86) * (0.93 + 0.07 * ease((t - 0.08) / 0.65) + t * 0.007)})`,
                  }}
                >
                  {clip ? <Capture clip={clip} t={t} wide={wide} /> : <Screen scene={scene} t={t} />}
                </div>
                <div
                  style={{
                    ...mid(tall ? "78%" : "97%"),
                    color: "#bbb6c0",
                    fontSize: 20,
                    letterSpacing: 3,
                  }}
                >
                  {clip ? "BETA RECORDING" : "ILLUSTRATED PREVIEW"}
                </div>
              </>
            )}
            {scene === 5 && (
              <div style={{ ...mid("54%"), textAlign: "center" }}>
                <div style={{ ...center, gap: 20, height: 178 }}>
                  {[["Space"], ["Alt", "P"], ["Ctrl", "Shift", "Y"]][key].map(
                    (x) => (
                      <div
                        key={x}
                        style={{
                          background: cream,
                          color: ink,
                          padding: "32px 53px",
                          fontSize: 69,
                          fontWeight: 800,
                          borderRadius: 30,
                          boxShadow: "0 13px 0 #bcae9a",
                          transform:
                            "translateY(" +
                            10 *
                              Math.sin(Math.PI * clamp((t - (hybrid ? 0 : key * 1.67)) * 2)) +
                            "px)",
                        }}
                      >
                        {x}
                      </div>
                    ),
                  )}
                </div>
                <div style={{ marginTop: 55, fontSize: 51 }}>
                  {hybrid ? "Back to video with the same keys." : ["Play or pause", "Always on top", "Switch to Music"][key]}
                </div>
              </div>
            )}
            {scene === 6 && (
              <div
                style={{
                  ...mid("60%"),
                  ...center,
                  gap: 35,
                  fontSize: wide ? 57 : 46,
                }}
              >
                {["Windows", "macOS", "Linux"].map((x, i) => (
                  <div
                    key={x}
                    style={{ opacity: ease((t - 0.45 - i * 0.33) / 0.42) }}
                  >
                    {!!i && (
                      <span style={{ color: orange, marginRight: 35 }}>/</span>
                    )}
                    {x}
                  </div>
                ))}
              </div>
            )}
          </>
        )}
      </AbsoluteFill>
      <div
        style={{
          ...abs,
          bottom: 0,
          height: 6,
          background: orange,
          width: (time / timeline.at(-1)) * 100 + "%",
        }}
      />
    </AbsoluteFill>
  );
}
const Root = () =>
  [
    ["Wide", 1920, 1080],
    ["Vertical", 1080, 1920],
    ["Square", 1080, 1080],
  ].flatMap(([id, width, height]) => [false, true].map(hybrid => (
    <Composition
      key={hybrid ? "Hybrid"+id : id}
      id={hybrid ? "Hybrid"+id : id}
      width={width} height={height}
      defaultProps={{hybrid}}
      component={Trailer}
      fps={24}
      durationInFrames={hybrid ? 720 : 840}
    />
  )));
registerRoot(Root);
