<?php

/*
 * Copyright (C) 2026 Andy
 * All rights reserved.
 */

namespace OPNsense\Turn\Api;

use OPNsense\Base\ApiControllerBase;
use OPNsense\Core\Backend;
use OPNsense\Turn\General;

/**
 * JSON feed for the dashboard widget (opnsense/www/js/widgets/Turn.js).
 */
class StatsController extends ApiControllerBase
{
    public function statsAction()
    {
        $model = new General();
        $backend = new Backend();

        $enabled = (string)$model->general->enabled === '1';
        $raw = trim((string)$backend->configdRun("turn service status", true));
        $running = stripos($raw, 'is running') !== false;

        return [
            'ok' => true,
            'enabled' => $enabled ? '1' : '0',
            'disabled' => $enabled ? '0' : '1',
            'running' => ($enabled && $running) ? '1' : '0',
            'engine' => (string)$model->general->engine,
            'listening_port' => (string)$model->general->listeningPort,
            'tls_enabled' => (string)$model->general->tlsEnabled,
            'tls_port' => (string)$model->general->tlsPort,
            'relay_min_port' => (string)$model->general->relayMinPort,
            'relay_max_port' => (string)$model->general->relayMaxPort,
            'realm' => (string)$model->general->realm,
            'bind_ip' => (string)$model->general->bindIp,
            'external_ip' => (string)$model->general->externalIp,
            'status_text' => $raw,
        ];
    }
}
