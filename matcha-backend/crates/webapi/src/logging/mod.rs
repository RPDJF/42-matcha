/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   mod.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: fclivaz <fclivaz@student.42lausanne.ch>    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/11 16:30:12 by fclivaz           #+#    #+#             */
/*   Updated: 2026/12/11 20:48:40 by fclivaz          ###   LAUSANNE.ch       */
/*                                                                            */
/* ************************************************************************** */

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;
use logger::Logger;
use netdev::Interface;
use std::net::SocketAddr;
use std::sync::OnceLock;
use std::time::Instant;

static IP_ADDRS: OnceLock<Vec<Interface>> = OnceLock::new();

//TODO: Check env variable for trusted proxies to use for header IP logging
pub async fn verbose_logger(
	ConnectInfo(addr): ConnectInfo<SocketAddr>,
	req: Request<Body>,
	next: Next,
) -> Response
{
	let method = req.method();
	let uri = req.uri().to_owned();
	let headers = req.headers();
	let addr_str = &addr.to_string();

	let ifaces = IP_ADDRS.get_or_init(|| {
		netdev::get_interfaces()
			.iter()
			.filter(|v| !v.is_loopback())
			.map(std::borrow::ToOwned::to_owned)
			.collect()
	});

	let mut trust = false;

	for iface in ifaces {
		for addr in iface.ipv4_addrs() {
			if addr.is_private() {
				trust = true;
			}
		}
	}

	let req_ip = if trust {
		headers
			.get("x-forwarded-for")
			.and_then(|v| v.to_str().ok())
			.and_then(|v| v.rsplit(',').next_back().map(str::trim))
			.unwrap_or(addr_str)
			.to_owned()
	} else {
		addr_str.clone()
	};
	Logger::info("API REQ", &format!("[{req_ip}] --> {method} {uri}"));

	let start = Instant::now();
	let res = next.run(req).await;
	let elapsed = start.elapsed();

	Logger::info(
		"API RES",
		&format!(
			"[{req_ip}] <-- {} {} {} ({:?})",
			res.status().as_u16(),
			res.status().canonical_reason().unwrap_or("?"),
			uri,
			elapsed
		),
	);

	res
}
