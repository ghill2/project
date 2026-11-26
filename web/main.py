import json
import sys
from pathlib import Path
from typing import Any

import pandas as pd
import plotly.graph_objects as go
import streamlit as st

RUN_DIR = Path(sys.argv[1] if len(sys.argv) > 1 else "/Users/g1/Desktop/advisor")

st.set_page_config(page_title="Advisor Bot", layout="wide")
st.title("🤖 Advisor Bot")
st.caption(str(RUN_DIR))

@st.cache_data(ttl=5)
def load_events() -> pd.DataFrame:
    return pd.read_parquet(RUN_DIR / "events.parquet").reset_index()

@st.cache_data(ttl=5)
def load_portfolio() -> pd.DataFrame:
    return pd.read_parquet(RUN_DIR / "portfolio.parquet").reset_index()

@st.cache_data(ttl=5)
def load_stats() -> pd.DataFrame:
    with open(RUN_DIR / "stats.json") as f:
        return json.load(f)

events: pd.DataFrame = load_events()
portfolio: pd.DataFrame = load_portfolio()
stats: dict[str, Any] = load_stats()

start_equity: float = stats["start_equity"]
end_equity: float = stats["end_equity"]
total_return: float = stats["total_return"]
max_drawdown: float = stats["max_drawdown"]
sharpe: float = stats["sharpe"]

m1, m2, m3, m4, m5 = st.columns(5)
m1.metric("START_EQUITY", f"£{start_equity:,.2f}")
m2.metric("END_EQUITY", f"£{end_equity:,.2f}")
m3.metric("TOTAL RETURN", f"{total_return:+.1%}")
m4.metric("MAX DRAWDOWN", f"{max_drawdown:.1%}")
m5.metric("SHARPE_RATIO", f"{sharpe:,.2f}")

instrument_count: int = len(stats["instrument_ids"])
position_count: int = len(events)
vol_target: float = stats["vol_target"]
costs: float = stats["costs"]
turnover: float = stats["turnover"]

m1, m2, m3, m4, m5 = st.columns(5)
m1.metric("INSTRUMENTS", f"{instrument_count}")
m2.metric("POSITIONS", f"{position_count}")
m3.metric("VOLATILITY TARGET", f"{vol_target:,.2f}")
m4.metric("COSTS", f"£{costs:,.2f}")
m5.metric("TURNOVER", f"£{turnover:,.2f}")

tab_positions, tab_equity = st.tabs(["Positions", "Equity"])

with tab_positions:
    st.dataframe(
        events,
        width="stretch",
        hide_index=True,
        height=650,
    )

with tab_equity:
    fig = go.Figure(
        go.Scattergl(
            x=portfolio["date"],
            y=portfolio["equity"],
            mode="lines",
            line=dict(color="#4f8cc9", width=2),
            fill="tozeroy",
        )
    )
    fig.update_layout(
        template="plotly_dark",
        dragmode="pan",
        xaxis=dict(rangeslider=dict(visible=True, thickness=0.08)),
        margin=dict(l=50, r=20, t=20, b=30),
        height=680,
    )
    st.plotly_chart(
        fig,
        width="stretch",
        config={
            "scrollZoom": True,
            "displaylogo": False,
            "modeBarButtonsToRemove": ["select2d", "lasso2d"],
        },
    )