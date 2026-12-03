<?php declare(strict_types=1);

namespace Demo\Controller;

use Symfony\Component\Routing\Attribute\Route;

class DemoController
{
    #[Route(path: '/demo', name: 'frontend.demo.page', methods: ['GET'])]
    public function index(): void
    {
    }
}
